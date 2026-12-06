import type { ButtonHTMLAttributes } from 'react'
import { cn } from '@/lib/utils'

/** The wooden button of the UI kit (art/ui/button.png, 9-slice). */
export function WoodButton({ className, type = 'button', ...props }: ButtonHTMLAttributes<HTMLButtonElement>) {
  return <button type={type} className={cn('rfp-button', className)} {...props} />
}
