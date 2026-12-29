import { html } from 'lit'
import { customElement } from 'lit/decorators'

import '../ui/nodes/cards/inline-on-demand'
import '../ui/nodes/cards/block-in-flow'
import '../ui/nodes/properties/authors'
import '../ui/nodes/properties/code/code'

import { Styled } from './styled'

/**
 * Web component representing a Stencila Schema `StyledInline` node
 *
 * @see https://github.com/stencila/stencila/blob/main/docs/reference/schema/styled/styled-inline.md
 */
@customElement('stencila-styled-inline')
export class StyledInline extends Styled {
  override render() {
    return html` <stencila-ui-inline-on-demand type="StyledInline">
      <div slot="body">
        <stencila-ui-node-authors type="StyledInline">
          <slot name="authors"></slot>
        </stencila-ui-node-authors>

        <stencila-ui-node-code
          type="StyledInline"
          code=${this.code}
          node-id=${this.id}
          language=${this.styleLanguage}
          read-only
        >
        </stencila-ui-node-code>
      </div>

      <slot name="content" slot="content"></slot>
    </stencila-ui-inline-on-demand>`
  }
}
