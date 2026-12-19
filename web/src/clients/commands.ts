import { NodeType } from '@stencila/types'

import type { NodeId } from '../types'

export interface DocumentCommand {
  command: string
  args: Array<null | boolean | number | string | object>
}

/**
 * The name of the `CustomEvent` for document commands emitted from the browser DOM
 */
const DOCUMENT_COMMAND_EVENT = 'stencila-document-command'

/**
 * Create a `CustomEvent` containing a `DocumentCommand`
 */
const documentCommandEvent = (command: DocumentCommand): CustomEvent =>
  new CustomEvent(DOCUMENT_COMMAND_EVENT, {
    detail: command,
    bubbles: true,
    composed: true,
  })

/**
 * Create a `patch-value` command event
 */
export const patchValue = (
  nodeType: NodeType,
  nodeId: NodeId,
  patchPath: string | number | Array<string | number>,
  value: null | boolean | number | string
) =>
  documentCommandEvent({
    command: 'patch-value',
    args: [nodeType, nodeId, patchPath, value],
  })

/**
 * Create a `patch-value-execute` command event
 */
export const patchValueExecute = (
  nodeType: NodeType,
  nodeId: NodeId,
  patchPath: string | number | Array<string | number>,
  value: null | boolean | number | string
) =>
  documentCommandEvent({
    command: 'patch-value-execute',
    args: [nodeType, nodeId, patchPath, value],
  })

/**
 * Create a `patch-clone` command event
 */
export const patchClone = (
  nodeType: NodeType,
  nodeId: NodeId,
  patchPath: string | number | Array<string | number>,
  cloneId: NodeId
) =>
  documentCommandEvent({
    command: 'patch-clone',
    args: [nodeType, nodeId, patchPath, cloneId],
  })

/**
 * Create an `invoke.insert-clones` command event
 */
export const insertClones = (nodeIds: NodeId[]) =>
  documentCommandEvent({
    command: 'invoke.insert-clones',
    args: [[nodeIds]],
  })

/**
 * Create a `merge-node` command event
 */
export const mergeNode = (oldNodeId: NodeId, newNodeId: NodeId) =>
  documentCommandEvent({
    command: 'merge-node',
    args: [oldNodeId, newNodeId],
  })

/**
 * Create a `run-node` command event
 */
export const runNode = (
  nodeType: NodeType,
  nodeId: NodeId,
  scope?: 'plus-before' | 'plus-after'
) =>
  documentCommandEvent({
    command: 'run-node',
    args: [nodeType, nodeId, scope],
  })

/**
 * Create a `cancel-node` command event
 */
export const cancelNode = (nodeType: NodeType, nodeId: NodeId) =>
  documentCommandEvent({
    command: 'cancel-node',
    args: [nodeType, nodeId],
  })

/**
 * Create an `delete-node` command event
 */
export const deleteNode = (nodeType: NodeType, nodeId: NodeId) =>
  documentCommandEvent({
    command: 'delete-node',
    args: [nodeType, nodeId],
  })
