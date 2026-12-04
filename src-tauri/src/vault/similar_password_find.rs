//! Read-only UTF-16 similarity pairs and center-based clusters, never passwords.
use super::quick_find::{Budget, Dereferencer};
use super::{VaultSession, FIELD_PASSWORD, FIELD_TITLE};
use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

const MAX_PASSWORDS: usize = 2_000;
const MAX_UNITS: usize = 4_096;
const MAX_MEMBERS: usize = 100_000;
const LIMIT: &str = "SIMILAR_PASSWORD_FIND_LIMIT";
const UNAVAILABLE: &str = "SIMILAR_PASSWORD_FIND_UNAVAILABLE";

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum SimilarPasswordFindMode {
    Pairs,
    Clusters,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SimilarPasswordFindPair {
    pub entry_a: String,
    pub entry_b: String,
    pub similarity: f32,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SimilarPasswordFindMember {
    pub entry_id: String,
    pub similarity: f32,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SimilarPasswordFindCluster {
    pub center_id: String,
    pub centrality: f32,
    pub members: Vec<SimilarPasswordFindMember>,
    pub above90: usize,
    pub above70: usize,
    pub above50: usize,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SimilarPasswordFindResult {
    pub revision: u64,
    pub mode: SimilarPasswordFindMode,
    pub pairs: Vec<SimilarPasswordFindPair>,
    pub clusters: Vec<SimilarPasswordFindCluster>,
}

// Nonnegative finite f32 bit order is score order. Better ties retain earlier
// preorder pairs; a reversed heap keeps only the weakest retained pair at top.
#[derive(Clone, Copy, PartialEq, Eq)]
struct RankedPair {
    score: u32,
    left: usize,
    right: usize,
}
impl Ord for RankedPair {
    fn cmp(&self, other: &Self) -> Ordering {
        self.score
            .cmp(&other.score)
            .then_with(|| other.left.cmp(&self.left))
            .then_with(|| other.right.cmp(&self.right))
    }
}
impl PartialOrd for RankedPair {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn distance(left: &[u16], right: &[u16], budget: &mut Budget<'_>) -> Result<usize, String> {
    let (short, long) = if left.len() <= right.len() {
        (left, right)
    } else {
        (right, left)
    };
    let mut previous = Zeroizing::new((0..=short.len()).collect::<Vec<usize>>());
    let mut current = Zeroizing::new(vec![0usize; short.len() + 1]);
    for (row, unit) in long.iter().enumerate() {
        budget.step(0)?;
        current[0] = row + 1;
        for (column, other) in short.iter().enumerate() {
            budget.step(0)?;
            current[column + 1] = (previous[column] + usize::from(unit != other))
                .min(current[column] + 1)
                .min(previous[column + 1] + 1);
        }
        std::mem::swap(&mut previous, &mut current);
    }
    Ok(previous[short.len()])
}

impl VaultSession {
    pub(crate) fn find_similar_passwords(
        &self,
        mode: SimilarPasswordFindMode,
        revision: u64,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<SimilarPasswordFindResult, String> {
        self.advanced_search_origin(revision)?;
        let db = self.require_db()?;
        let mut budget = Budget {
            deadline: Instant::now() + Duration::from_secs(2),
            steps: 0,
            bytes: 0,
            cancelled,
        };
        let rows = super::password_find_rows::collect_rows(db, &mut budget, LIMIT, UNAVAILABLE)?;
        let mut resolver = Dereferencer {
            db,
            rows: &rows,
            budget: &mut budget,
            stack: Vec::new(),
            passive_values: Some(super::password_find_values::PasswordFindValues::new(
                self.path.as_deref().unwrap_or_default(),
            )),
        };
        let mut passwords = Vec::new();
        for (position, row) in rows.iter().enumerate() {
            resolver.budget.step(0)?;
            if !row.searchable {
                continue;
            }
            let entry = db.entry(row.id).ok_or(UNAVAILABLE)?;
            if entry.get(FIELD_TITLE) == Some("<TAN>") {
                continue;
            }
            let value =
                resolver.compile_entry(&entry, entry.get(FIELD_PASSWORD).unwrap_or_default(), 0)?;
            if value.is_empty() {
                continue;
            }
            if passwords.len() >= MAX_PASSWORDS {
                return Err(LIMIT.into());
            }
            let mut units = Zeroizing::new(Vec::new());
            for unit in value.encode_utf16() {
                resolver.budget.step(2)?;
                if units.len() >= MAX_UNITS {
                    return Err(LIMIT.into());
                }
                units.push(unit);
            }
            passwords.push((position, units));
        }
        let n = passwords.len();
        let count = (n / 2).max(20);
        let mut best: BinaryHeap<Reverse<RankedPair>> = BinaryHeap::new();
        let mut matrix = if mode == SimilarPasswordFindMode::Clusters {
            resolver.budget.step(n * n * std::mem::size_of::<f32>())?;
            Some(Zeroizing::new(vec![0f32; n * n]))
        } else {
            None
        };
        for left in 0..n {
            for right in left + 1..n {
                resolver.budget.step(0)?;
                let a = &passwords[left].1;
                let b = &passwords[right].1;
                resolver.budget.step((a.len() + b.len()) * 2)?;
                if a.as_slice() == b.as_slice() {
                    continue;
                }
                let edits = distance(a, b, resolver.budget)?;
                // Match the official single-precision UTF-16 formula.
                let score = 1.0f32 - edits as f32 / a.len().max(b.len()) as f32;
                if !score.is_finite() || !(0.0..1.0).contains(&score) {
                    return Err(UNAVAILABLE.into());
                }
                if let Some(matrix) = matrix.as_mut() {
                    matrix[left * n + right] = score;
                    matrix[right * n + left] = score;
                } else {
                    let pair = RankedPair {
                        score: score.to_bits(),
                        left,
                        right,
                    };
                    if best.len() < count {
                        best.push(Reverse(pair));
                    } else if best.peek().is_some_and(|Reverse(weakest)| pair > *weakest) {
                        best.pop();
                        best.push(Reverse(pair));
                    }
                }
            }
        }
        // Password allocations are no longer needed for sorting/presentation.
        let positions: Vec<usize> = passwords.iter().map(|(position, _)| *position).collect();
        drop(passwords);
        let mut pairs = Vec::new();
        let mut clusters = Vec::new();
        if let Some(matrix) = matrix {
            let mut sums = Zeroizing::new(vec![0f32; n]);
            for left in 0..n {
                for right in left + 1..n {
                    resolver.budget.step(0)?;
                    let score = matrix[left * n + right];
                    let weight = score / (1.0f32 - score);
                    sums[left] += weight;
                    sums[right] += weight;
                }
            }
            if sums.iter().any(|score| !score.is_finite()) {
                return Err(UNAVAILABLE.into());
            }
            let mut centers: Vec<usize> = (0..n).collect();
            centers.sort_unstable_by(|a, b| sums[*b].total_cmp(&sums[*a]).then_with(|| a.cmp(b)));
            let mut total_members = 0usize;
            for center in centers {
                resolver.budget.step(0)?;
                let mut members = Vec::new();
                for other in 0..n {
                    resolver.budget.step(0)?;
                    let score = matrix[center * n + other];
                    if score > 0.5f32 {
                        members.push((other, score));
                    }
                }
                if members.is_empty() {
                    continue;
                }
                total_members = total_members.saturating_add(members.len());
                if total_members > MAX_MEMBERS {
                    return Err(LIMIT.into());
                }
                members.sort_unstable_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
                let above90 = members.iter().filter(|(_, score)| *score > 0.9f32).count();
                let above70 = members.iter().filter(|(_, score)| *score > 0.7f32).count();
                let above50 = members.len();
                let mut copied = Vec::new();
                for (other, similarity) in members {
                    resolver.budget.step(0)?;
                    copied.push(SimilarPasswordFindMember {
                        entry_id: rows[positions[other]].id.uuid().to_string(),
                        similarity,
                    });
                }
                clusters.push(SimilarPasswordFindCluster {
                    center_id: rows[positions[center]].id.uuid().to_string(),
                    centrality: sums[center],
                    members: copied,
                    above90,
                    above70,
                    above50,
                });
                if clusters.len() >= count.min(n) {
                    break;
                }
            }
        } else {
            let mut ordered: Vec<RankedPair> = best.into_iter().map(|Reverse(pair)| pair).collect();
            ordered.sort_unstable_by(|a, b| b.cmp(a));
            for pair in ordered {
                resolver.budget.step(0)?;
                pairs.push(SimilarPasswordFindPair {
                    entry_a: rows[positions[pair.left]].id.uuid().to_string(),
                    entry_b: rows[positions[pair.right]].id.uuid().to_string(),
                    similarity: f32::from_bits(pair.score),
                });
            }
        }
        resolver.budget.step(0)?;
        Ok(SimilarPasswordFindResult {
            revision: self.revision,
            mode,
            pairs,
            clusters,
        })
    }
}
