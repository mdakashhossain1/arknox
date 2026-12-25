// The sample sheet of the logo looks exists only under `astro dev`, so no build can ship it.
export const devSheets = {
  name: 'dev-sheets',
  hooks: {
    'astro:config:setup': ({ command, injectRoute }) => {
      if (command === 'dev') injectRoute({ pattern: '/dev/logo-seasons', entrypoint: './src/dev/logo-seasons.astro' });
    },
  },
};
