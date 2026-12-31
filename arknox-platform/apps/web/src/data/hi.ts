import * as set from '@hugeicons/core-free-icons';
import type { IconSvgElement } from '@hugeicons/react';
import { iconNames } from './iconNames';

const pascal = (name: string) => name.split('-').map((part) => part[0].toUpperCase() + part.slice(1)).join('');

export const hi = (name: string): IconSvgElement => {
  const icon = (set as Record<string, IconSvgElement>)[`${pascal(iconNames[name] ?? name)}Icon`];
  if (!icon) throw new Error(`Unknown icon: ${name}`);
  return icon;
};
