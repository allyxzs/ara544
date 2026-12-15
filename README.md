# ARA 544 · Família

![Demonstração do ARA 544](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo do ARA 544: geladeira com ímãs coloridos">

**O quadro de recados da geladeira, agora com placar — agenda, tarefas e memórias da casa, sem sair de casa.**

O ARA 544 é o agente de domínio de **família** da família ARA: agenda da
semana, tarefas da casa com pontos por pessoa, aniversários que se aproximam
e as memórias presas no ímã. Tudo local e privado, em Rust só com a
biblioteca padrão (nenhuma crate externa) — sem conta, sem nuvem, sem
sincronizar a vida da sua família com servidor de ninguém.

![Interface: porta da geladeira com ímãs e bilhetes](assets/print.png)

## O que ele faz

- **Tarefas com pontos**: cada tarefa vale pontos; o placar mostra quem fez o
  quê, quantos pontos ainda estão no quadro e o desequilíbrio da casa —
  com um empurrão gentil para quem está com menos pontos.
- **Agenda da semana**: compromissos por dia (seg a dom), com hora e quem vai.
- **Aniversários**: conta os dias até o próximo aniversário de cada membro
  (inclui 29/02 comemorado em 28/02 em ano não bissexto) e avisa com 14 dias
  de antecedência — tempo de pensar no bolo.
- **Memórias**: datas e títulos guardados, com a mais recente em destaque.
- **Arquivo simples e seu**: um texto com uma linha por registro
  (`membro|Ana|01-10`, `tarefa|Lavar a louça|Ana|2|feita`, …), editável em
  qualquer editor. Veja [`exemplo/familia-andrade.txt`](exemplo/familia-andrade.txt).

## Exemplo real (a demo)

```console
$ ./bin/ara544 demo
Família — quadro da geladeira (referência 2026-12-15)
  4 membros · tarefas 7/10 feitas · 7 pontos ainda no quadro
  placar de pontos: Ana 8 · Bruno 3 · Clara 3 · Davi 1 (desequilíbrio 7)
  compromissos na semana: seg 1 · ter 1 · qua 1 · qui 1 · sex 1 · sab 1 · dom 1
  🎂 Davi: faltam 3 dias
  🎂 Bruno: faltam 10 dias
  🎂 Ana: faltam 26 dias
  🎂 Clara: faltam 170 dias
  📷 memória mais recente: 2026-12-06 — Montamos a árvore de Natal ouvindo vinil
  📌 Davi está com menos pontos — que tal uma tarefa leve?
```

![Gráfico gerado pelo próprio código](assets/grafico.svg)

## Como rodar

Requer Rust/cargo (sem crates para baixar).

```console
cargo build --release
./bin/ara544 demo
./bin/ara544 analisar exemplo/familia-andrade.txt
./bin/ara544 grafico          # regenera assets/grafico.svg
./bin/ara544 serve            # interface web local
```

## Interface web

`./bin/ara544 serve` sobe em **http://127.0.0.1:5440/** (só localhost): a
porta verde-menta da geladeira, com alça, ímãs de letras coloridos e bilhetes
tortinhos — tarefas, semana da família, “não esquecer!” e memórias. Dá para
prender uma tarefa nova pelo formulário; o placar recalcula na hora pela API
local.

## API JSON (local)

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara544","porta":5440}` |
| `GET /api/demo` | família da demo + resumo (placar, aniversários, alertas) |
| `POST /api/analisar` | recebe o arquivo-texto da família e devolve o resumo |

## Testes

```console
make test    # 5 testes de integração: placar, aniversários, parser, gráfico/JSON
make check   # testes + demo + gráfico conferido byte a byte
```

## Privacidade

Local e privado por desenho: sem conta, sem nuvem, sem telemetria, sem CDN.
O servidor escuta só em `127.0.0.1`. Os recados da sua geladeira continuam
sendo só da sua casa.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
