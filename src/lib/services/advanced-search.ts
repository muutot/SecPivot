import type { AdvancedSearchQuery } from "$lib/utils/entry-search";
import { initialSearchQuery, DEFAULT_SEARCH_OPTIONS } from "$lib/utils/advanced-search-options";
import type { NativeAdvancedSearchResult } from "$lib/types/vault";
import { QuickFindController, type QuickFindState } from "$lib/services/quick-find";

export interface NativeAdvancedSearchContext {
  sessionId: string;
  epoch: symbol;
  revision: number;
  query: AdvancedSearchQuery;
  whenCurrent: () => boolean;
}
interface Options {
  query: (
    context: NativeAdvancedSearchContext,
    requestId: string,
    whenCurrent: () => boolean,
  ) => Promise<NativeAdvancedSearchResult>;
  cancel: (requestId: string) => Promise<void>;
  publish: (state: QuickFindState) => void;
}

// Use the existing debounce/cancellation/generation owner with a complete query
// identity. This instance and its native state are independent of Quick Find.
const identityOptions = Object.freeze({
  searchInPasswords: false,
  derefData: false,
  excludeExpired: false,
});
function queryIdentity(query: AdvancedSearchQuery): string {
  return JSON.stringify(initialSearchQuery(query, DEFAULT_SEARCH_OPTIONS));
}
export class NativeAdvancedSearchController {
  private controller: QuickFindController;

  constructor(options: Options) {
    this.controller = new QuickFindController({
      query: async (context, requestId, whenCurrent) => {
        const query = JSON.parse(context.query) as AdvancedSearchQuery;
        try {
          const result = await options.query({ ...context, query }, requestId, whenCurrent);
          return { ...result, options: identityOptions };
        } catch (error) {
          // Only retry the native busy/cancellation categories. The controller
          // publishes a boolean failure; no query/pattern/value is displayed.
          const message = String(error);
          if (message.includes("ADVANCED_SEARCH_BUSY")) throw new Error("QUICK_FIND_BUSY");
          if (message.includes("ADVANCED_SEARCH_CANCELLED"))
            throw new Error("QUICK_FIND_CANCELLED");
          throw new Error("ADVANCED_SEARCH_UNAVAILABLE");
        }
      },
      cancel: options.cancel,
      publish: options.publish,
    });
  }
  update(context: NativeAdvancedSearchContext | null): void {
    this.controller.update(
      context
        ? { ...context, query: queryIdentity(context.query), options: identityOptions }
        : null,
    );
  }
  matches(context: Omit<NativeAdvancedSearchContext, "whenCurrent">): boolean {
    return this.controller.matches({
      ...context,
      query: queryIdentity(context.query),
      options: identityOptions,
    });
  }
  dispose(): void {
    this.controller.dispose();
  }
}
