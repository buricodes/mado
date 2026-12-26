import { find } from '../mado/library';
import type { Found, View } from '../mado/types';

export type Saving = { id: string; part: number };

export function savedText(view: View, found: Found, saving?: Saving) {
  if (saving?.id === found.id) return saving.part ? `Saving ${Math.round(saving.part * 100)}%` : 'Saving';
  return find(view.library, found.id) ? 'Saved' : 'Save';
}
