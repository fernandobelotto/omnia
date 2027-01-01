# Omnia: como editar a sua lista

A lista vem do arquivo **`projects.json`**. Salvou o arquivo, a tela muda na hora.
O Omnia nunca procura projetos sozinho: só aparece o que está no arquivo.

Para abrir o arquivo, clique em **Ajustes** (canto de baixo, à esquerda) e em **Abrir**.
Ele fica em `%APPDATA%\Omnia`.

## Editar a lista

Cada projeto é um bloco dentro de `"projects"`. A chave (`"Apps/meu-app"`) é a identidade dele: não mude depois de criada.

```json
"Apps/meu-app": {
  "name": "Meu App",
  "type": "App web",
  "description": "O que ele faz, em uma ou duas frases.",
  "category": "Apps",
  "folder": "C:/Projetos/meu-app",
  "actions": [{ "name": "Iniciar", "command": "npm run dev" }]
}
```

| Campo | Para que serve |
|---|---|
| `name`, `category` | Obrigatórios. Uma categoria nova aparece sozinha no menu. |
| `folder` **ou** `github` | Um dos dois. `folder`: onde está no PC, com `/`. `github`: `"dono/repositorio"`, para o que só existe no GitHub. |
| `type`, `description`, `note` | Textos. `note` aparece embaixo dos botões. |
| `icon`, `images`, `video` | Caminhos a partir da pasta do projeto. `images` é uma lista. |
| `copies` | Lista de outros lugares onde há cópia dele. |
| `suggestedName` | Sugestão ao dar nome novo à pasta. |
| `actions` | Botões. Cada um tem `name` e **um** destes: `command` (terminal), `page` (abre um HTML num endereço local) ou `program` (um .exe). Opcionais: `in` (subpasta), `requires` (arquivo que tem de existir), `hint`. |
| `hasMyChanges` | `true` num projeto de terceiros em que há trabalho seu. |
| `skipSize` | `true` para não medir o tamanho (pastas enormes). |
| `backup` | Fixa a situação à mão: `{ "state": "none", "label": "Sem Git", "text": "..." }`. Estados: `none`, `pending`, `ok`, `thirdparty`. |
| `editedAt`, `sizeMB` | Só para pastas que o app não lê (as do WSL). |

Opcional, ao lado de `"projects"`: `"root": "C:/Projetos"`. Com ela, `"folder": "meu-app"` quer dizer `C:/Projetos/meu-app`.

As categorias aparecem no menu na mesma ordem em que estão no arquivo. `Terceiros` (ou `Third-party`) é a única com regra própria: o que está nela não conta como "sem cópia", porque dá para baixar de novo.

Os tamanhos da lista e da tela **Espaço** são medidos pelo app: ao abrir pela primeira vez, a cada 6 horas e no botão de atualizar. Se um projeto está dentro de outro, a tela Espaço conta cada arquivo uma vez só.

Se o arquivo ficar com erro, o app mostra a linha do erro e continua com a última versão boa.

## Listas do Omnia 1.0

A versão 1.0 usava nomes em português (`projetos.json`, `nome`, `pasta`, `acoes`). Eles continuam funcionando: você não precisa mudar nada.

## Outros arquivos

- `names.json`: nomes novos que você escolheu. `remove.json`: projetos marcados para remover. Marcar e dar nome só guardam a escolha; nenhuma pasta muda.
- `favorites.json`: os projetos que você marcou com a estrela.
- `removed.json`: os blocos dos projetos que você mandou para a Lixeira ou tirou da lista. Se restaurar uma pasta, copie o bloco dela de volta para a lista.
- `config.json`: ajustes do app. `cache.json`, `github.json`, `media\`, `webview\`: feitos pelo app; podem ser apagados com ele fechado.

## Programas opcionais

- **Git**: mostra se cada projeto tem cópia e o que falta enviar.
- **GitHub CLI** (`gh`, com login feito): mostra os dados dos projetos que só existem no GitHub.
- **ffmpeg**: reduz as imagens e tira uma foto dos vídeos. Sem ele, o app usa as imagens originais.
