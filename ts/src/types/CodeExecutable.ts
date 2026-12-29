// Generated file; do not edit. See https://github.com/stencila/stencila/tree/main/rust/schema-gen

import { Author } from "./Author.js";
import { Executable } from "./Executable.js";
import { ExecutionBounds } from "./ExecutionBounds.js";

/**
 * An abstract base type for executable code nodes.
 */
export class CodeExecutable extends Executable {
  // @ts-expect-error 'not assignable to the same property in base type'
  type: "CodeExecutable";

  /**
   * The code.
   */
  code: string;

  /**
   * The programming language of the code.
   */
  programmingLanguage?: string;

  /**
   * The environment in which code should be executed.
   */
  executionBounds?: ExecutionBounds;

  /**
   * The execution bounds, if any, on the last execution.
   */
  executionBounded?: ExecutionBounds;

  /**
   * The authors of the executable code.
   */
  authors?: Author[];

  constructor(code: string, options?: Partial<CodeExecutable>) {
    super();
    this.type = "CodeExecutable";
    if (options) Object.assign(this, options);
    this.code = code;
  }
}

/**
* Create a new `CodeExecutable`
*/
export function codeExecutable(code: string, options?: Partial<CodeExecutable>): CodeExecutable {
  return new CodeExecutable(code, options);
}
