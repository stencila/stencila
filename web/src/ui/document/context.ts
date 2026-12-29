import { createContext } from '@lit/context'

/**
 * States for the display of node markers
 */
export type NodeMarkerState = 'hidden' | 'hover-only' | 'show-all'

/**
 * Context controlling the display of various components within the document
 */
export type DocumentContext = {
  /**
   * The current node markers display state
   */
  nodeMarkerState: NodeMarkerState
}

export const documentContext =
  createContext<DocumentContext>('document-context')
