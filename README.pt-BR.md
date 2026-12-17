<p align="center"><img src="assets/demo.gif" alt="ARA 1191 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1191 logo" width="120"></p>

# ARA 1191 — Guia de Relações Saudáveis

**Seis gemas numa coroa: comunicação, respeito, limites, confiança, autonomia e reparação — avaliados, indexados e orientados, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1191/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1191 é um guia educacional para relações mais saudáveis. Você dá notas de 0 a 5 para seis pilares — comunicação, respeito, limites, confiança, autonomia e reparação — e ele calcula a média, um índice de 0–100, uma faixa (base forte / em crescimento / precisa de atenção / frágil), os pilares mais forte e mais fraco, e três próximos passos práticos para cada pilar abaixo de 3 (ou passos de manutenção quando nenhum está fraco).

- Controles deslizantes por pilar; as seis gemas da coroa mudam de cor com cada nota
- Orientação prática por pilar fraco, do mais fraco para o menos fraco
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI (`--lang en|pt|es`) + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1191](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1191 demo
./bin/ara1191 demo --lang pt
./bin/ara1191 assess exemplo/pilares.json
./bin/ara1191 grafico assets/grafico.svg
./bin/ara1191 serve   # http://127.0.0.1:11910
make check
```

## Demo determinística

```text
ARA 1191 — Guia de Relações Saudáveis (demo, 2026-12-17)
- Comunicação    4.0/5
- Respeito       4.5/5
- Limites        2.5/5
- Confiança      3.5/5
- Autonomia      4.0/5
- Reparação      2.0/5
média 3.42/5 · índice 68.4/100 · Em crescimento · mais forte Respeito · mais fraco Reparação
orientação Reparação: repair_pause, repair_apologize, repair_plan
orientação Limites: bound_name, bound_say_no, bound_respect_no
```

## Exemplo de entrada

Veja [`exemplo/pilares.json`](exemplo/pilares.json) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline. Notas de 0–5 por pilar; chaves em português/espanhol também são aceitas.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1191","porta":11910}` |
| GET | `/api/demo` | avaliação da demo determinística |
| POST | `/api/assess` | avalia `{"communication":4,...}` (notas 0–5) |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1:11910`, offline, sem telemetria, sem CDN e sem nuvem. Suas respostas nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Este é um **guia apenas educacional**: não substitui terapia nem um profissional qualificado, e uma nota aqui não é diagnóstico de relação nenhuma. Se houver violência, abuso ou risco, procure ajuda profissional e os serviços locais de emergência imediatamente.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
