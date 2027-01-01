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

const brandColors: Record<string, string> = {'flutter': '02569B', 'react': '61DAFB', 'rust': '000000', 'kotlin': '7F52FF', 'swift': 'F05138', 'openjdk': '000000', 'python': '3776AB', 'nodedotjs': '5FA04E', 'php': '777BB4', 'laravel': 'FF2D20', 'angular': '0F0F11', 'vuedotjs': '4FC08D', 'rubyonrails': 'D30001', 'wordpress': '21759B', 'docker': '2496ED', 'amazonwebservices': 'FF9900', 'git': 'F05032'};

export function brandColor(name: string) {
  return brandColors[name];
}
