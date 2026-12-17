# Auto-Type URL HOST shape

This bounded development unit aligns IPv6 HOST projection with the Windows
`System.Uri` result and records a deliberate product decision for IDNA hosts.

## IPv6 projection

The Windows PowerShell 5.1 (`5.1.29712.1000`) / .NET Framework
`System.Uri.Host` characterization presents IPv6 addresses as eight bracketed
four-digit uppercase hexadecimal groups. For example, `http://[::1]/` projects
`[0000:0000:0000:0000:0000:0000:0000:0001]`, and the IPv4-mapped form
`[::ffff:192.0.2.128]` projects
`[0000:0000:0000:0000:0000:FFFF:C000:0280]`.

`platform/autotype/metadata.rs::uri_host` applies that shape to parsed IPv6
hosts for HTTP(S), WS(S), FTP, file and mailto projections. IPv4 addresses keep
their dotted decimal form, while domains keep the pinned parser's canonical
lowercase form. PORT, PATH, USERINFO, terminal-text ownership and URL admission
do not change. No network, DNS, filesystem, provider, clipboard, command or OS
input operation is added.

One metadata group checks compressed, expanded, mixed-case and IPv4-mapped
IPv6 inputs across the supported schemes, plus their existing default/nondefault
ports. The original length/query/IPv6/IDNA test now asserts the executed
official IPv6 value instead of pinning the compressed native value as a
difference.

## IDNA decision

SecPivot keeps canonical lowercase DNS-safe A-label (`xn--`) output for IDNA
hosts. It does not preserve the original Unicode presentation that .NET
Framework `System.Uri.Host` exposes.

.NET Framework's Unicode HOST presentation depends on its IDN parsing mode and
legacy casing behavior; for example, it lowercases selected non-ASCII Latin
letters while leaving other uppercase scripts or compatibility characters
unchanged. Reproducing that surface would be runtime-specific and would make
the Auto-Type output less predictable across desktop platforms. The canonical
A-label is stable, ASCII, unambiguous and already validated by the pinned URL
parser. This is a deliberate divergence, not an unresolved gap.

The verifier must independently execute the official IPv6 comparisons, the
affected metadata and existing entry URL groups, and the unified verification
gate before TODO closure. The historical
[URL acceptance report](AUTOTYPE-URL-VERIFICATION-20261207.md) remains unchanged
as the record of the earlier compressed-IPv6 and Unicode-IDNA differences.
