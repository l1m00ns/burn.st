# @burnst/web

Console web expérimentale de Burn.st : **Next.js 16**, **React 19**, **Zustand 5**, **Tailwind CSS 4**, **TypeScript 5.9**, **lucide-react**.

```bash
pnpm install
pnpm dev      # http://localhost:3000
pnpm check    # tsc --noEmit + eslint .
pnpm build    # build production
```

Depuis la racine du monorepo, utiliser `pnpm web:dev`, `pnpm web:check`, `pnpm web:build`.

> Démonstration d'interface uniquement : aucun site réel n'est chargé, aucun secret n'est persisté. Le moteur, le coffre, le bouclier et Tor vivent dans les crates Rust à la racine du dépôt.

Documentation complète : [`docs/WEB.md`](../../docs/WEB.md).
