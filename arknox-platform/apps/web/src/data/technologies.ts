import { icons } from '@iconify-json/simple-icons';

type Technology = { name: string; icon: string; featured?: boolean };

export const technologies: Technology[] = [
  { name: 'Flutter', icon: 'flutter' },
  { name: 'React', icon: 'react', featured: true },
  { name: 'Rust', icon: 'rust' },
  { name: 'Kotlin', icon: 'kotlin' },
  { name: 'Swift', icon: 'swift' },
  { name: 'Java', icon: 'openjdk' },
  { name: 'Python', icon: 'python' },
  { name: 'Node.js', icon: 'nodedotjs' },
  { name: 'PHP', icon: 'php' },
  { name: 'Laravel', icon: 'laravel' },
  { name: 'Angular', icon: 'angular' },
  { name: 'Vue.js', icon: 'vuedotjs' },
  { name: 'Ruby on Rails', icon: 'rubyonrails' },
  { name: 'WordPress', icon: 'wordpress' },
  { name: 'Docker', icon: 'docker' },
  { name: 'AWS', icon: 'amazonwebservices' },
  { name: 'Git', icon: 'git' },
];

export const orbiting = ['flutter', 'react', 'kotlin', 'swift', 'python', 'nodedotjs', 'laravel', 'php', 'angular'] as const;

export function brandIcon(name: string) {
  const icon = icons.icons[name];
  if (!icon) throw new Error(`Unknown brand icon: ${name}`);
  return icon.body;
}
