const query = matchMedia('(prefers-color-scheme: dark)');
export const theme = $state({ dark: query.matches });
query.addEventListener('change', () => (theme.dark = query.matches));
