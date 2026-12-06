import type { HTMLAttributes } from 'react'
import { cn } from '@/lib/utils'

/** The parchment panel in its wood frame (art/ui/panel.png, 9-slice). */
export function Panel({ className, ...props }: HTMLAttributes<HTMLElement>) {
  return <section className={cn('rfp-panel', className)} {...props} />
}
