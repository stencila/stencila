// Generated file; do not edit. See https://github.com/stencila/stencila/tree/main/rust/schema-gen

import { Author } from "./Author.js";
import { CompilationDigest } from "./CompilationDigest.js";
import { CompilationMessage } from "./CompilationMessage.js";
import { Entity } from "./Entity.js";
import { ImageObject } from "./ImageObject.js";

/**
 * An abstract base type for mathematical content.
 */
export class Math extends Entity {
  // @ts-expect-error 'not assignable to the same property in base type'
  type: "Math";

  /**
   * The code of the equation in the `mathLanguage`.
   */
  code: string;

  /**
   * The language used for the equation e.g tex, mathml, asciimath.
   */
  mathLanguage?: string;

  /**
   * The authors of the math.
   */
  authors?: Author[];

  /**
   * A digest of the `code` and `mathLanguage`.
   */
  compilationDigest?: CompilationDigest;

  /**
   * Messages generated while parsing and compiling the math expression.
   */
  compilationMessages?: CompilationMessage[];

  /**
   * The MathML transpiled from the `code`.
   */
  mathml?: string;

  /**
   * Images of the math.
   */
  images?: ImageObject[];

  constructor(code: string, options?: Partial<Math>) {
    super();
    this.type = "Math";
    if (options) Object.assign(this, options);
    this.code = code;
  }
}

/**
* Create a new `Math`
*/
export function math(code: string, options?: Partial<Math>): Math {
  return new Math(code, options);
}
