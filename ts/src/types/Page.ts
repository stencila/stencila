// Generated file; do not edit. See https://github.com/stencila/stencila/tree/main/rust/schema-gen

import { Block } from "./Block.js";
import { StyledBlock } from "./StyledBlock.js";

/**
 * A page in a document.
 */
export class Page extends StyledBlock {
  // @ts-expect-error 'not assignable to the same property in base type'
  type: "Page";

  constructor(code: string, content: Block[], options?: Partial<Page>) {
    super(code, content);
    this.type = "Page";
    if (options) Object.assign(this, options);
    this.code = code;
    this.content = content;
  }
}

/**
* Create a new `Page`
*/
export function page(code: string, content: Block[], options?: Partial<Page>): Page {
  return new Page(code, content, options);
}
