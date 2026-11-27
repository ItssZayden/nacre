<!--
  Coquille minimale pour la mesure du démarrage (tâche 1.0.3) :
  même structure que l'app finale (arbre, éditeur, panneau), sans contenu.
  Les textes en dur seront remplacés par Fluent à la tâche 1.6.2.
-->
<main class="shell">
  <nav class="sidebar" aria-label="Fichiers"></nav>
  <section class="editor" aria-label="Éditeur">
    <p class="hint">Nacre</p>
  </section>
  <aside class="panel" aria-label="Panneau latéral"></aside>
</main>

<style>
  .shell {
    display: grid;
    grid-template-columns: 260px 1fr 280px;
    height: 100vh;
  }
  .sidebar,
  .panel {
    background: var(--bg-side);
    border-color: var(--border);
  }
  .sidebar { border-right: 1px solid var(--border); }
  .panel { border-left: 1px solid var(--border); }
  .editor {
    display: grid;
    place-items: center;
  }
  .hint {
    color: var(--text-muted);
    font-size: 1.5rem;
    letter-spacing: 0.1em;
  }
</style>
