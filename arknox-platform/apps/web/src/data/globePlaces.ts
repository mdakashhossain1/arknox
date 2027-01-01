type GlobePlace = { code: string; lat: number; lon: number; image: string; landmark: 'globe_in' | 'globe_us' | 'globe_gb' | 'globe_ae' | 'globe_sg' | 'globe_au' | 'globe_za'; hub?: boolean };

export const globePlaces: GlobePlace[] = [
  { code: 'IN', lat: 22, lon: 79, image: 'in', landmark: 'globe_in', hub: true },
  { code: 'US', lat: 40.71, lon: -74, image: 'us', landmark: 'globe_us' },
  { code: 'GB', lat: 51.5, lon: -0.12, image: 'gb', landmark: 'globe_gb' },
  { code: 'AE', lat: 25.2, lon: 55.3, image: 'ae', landmark: 'globe_ae' },
  { code: 'SG', lat: 1.35, lon: 103.8, image: 'sg', landmark: 'globe_sg' },
  { code: 'AU', lat: -33.87, lon: 151.21, image: 'au', landmark: 'globe_au' },
  { code: 'ZA', lat: -33.92, lon: 18.42, image: 'za', landmark: 'globe_za' },
];

export const globeArcs: [number, number][] = [
  [0, 1],
  [0, 2],
  [0, 3],
  [0, 4],
  [0, 5],
  [0, 6],
  [1, 2],
  [2, 3],
  [3, 4],
  [4, 5],
];

export const globeCredits = [
  { place: 'IN', title: 'Taj Mahal (Edited).jpeg', author: 'Yann, edited by Jim Carter', licence: 'CC BY-SA 4.0', url: 'https://commons.wikimedia.org/wiki/File:Taj_Mahal_(Edited).jpeg' },
  { place: 'US', title: 'Statue of Liberty frontal 2 crop.JPG', author: 'Daniel Schwen', licence: 'Public domain', url: 'https://commons.wikimedia.org/wiki/File:Statue_of_Liberty_frontal_2_crop.JPG' },
  { place: 'GB', title: 'Clock Tower - Palace of Westminster, London - May 2007.jpg', author: 'Diliff', licence: 'CC BY 2.5', url: 'https://commons.wikimedia.org/wiki/File:Clock_Tower_-_Palace_of_Westminster,_London_-_May_2007.jpg' },
  { place: 'AE', title: 'The Dubai Fountain & Burj Khalifa Pixabay.jpg', author: 'Christian Raggini', licence: 'CC0', url: 'https://commons.wikimedia.org/wiki/File:The_Dubai_Fountain_%26_Burj_Khalifa_Pixabay.jpg' },
  { place: 'SG', title: 'Marina Bay Sands Singapore 2026 2.jpg', author: 'kallerna', licence: 'CC BY-SA 4.0', url: 'https://commons.wikimedia.org/wiki/File:Marina_Bay_Sands_Singapore_2026_2.jpg' },
  { place: 'AU', title: 'Sydney Opera House - Dec 2008.jpg', author: 'Diliff', licence: 'CC BY-SA 3.0', url: 'https://commons.wikimedia.org/wiki/File:Sydney_Opera_House_-_Dec_2008.jpg' },
  { place: 'ZA', title: 'Table Mountain Cape Town.jpg', author: 'Tracy Hunter', licence: 'CC BY 2.0', url: 'https://commons.wikimedia.org/wiki/File:Table_Mountain_Cape_Town.jpg' },
];
