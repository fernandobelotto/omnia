# Omnia: como editar a sua lista

A lista vem do arquivo **`projetos.json`**. Salvou o arquivo, a tela muda na hora.
O Omnia nunca procura projetos sozinho e nunca apaga nada: só aparece o que está no arquivo.

Para abrir o arquivo, clique em **Ajustes** (canto de baixo, à esquerda) e em **Abrir**.
Ele fica em `%APPDATA%\Omnia`.

## Editar a lista

Cada projeto é um bloco dentro de `"projetos"`. A chave (`"Apps/meu-app"`) é a identidade dele: não mude depois de criada.

```json
"Apps/meu-app": {
  "nome": "Meu App",
  "tipo": "App web",
  "descricao": "O que ele faz, em uma ou duas frases.",
  "categoria": "Apps",
  "pasta": "C:/Projetos/meu-app",
  "acoes": [{ "nome": "Iniciar", "comando": "npm run dev" }]
}
```

| Campo | Para que serve |
|---|---|
| `nome`, `categoria` | Obrigatórios. Uma categoria nova aparece sozinha no menu. |
| `pasta` **ou** `github` | Um dos dois. `pasta`: onde está no PC, com `/`. `github`: `"dono/repositorio"`, para o que só existe no GitHub. |
| `tipo`, `descricao`, `nota` | Textos. `nota` aparece embaixo dos botões. |
| `icone`, `imagens`, `video` | Caminhos a partir da pasta do projeto. `imagens` é uma lista. |
| `copias` | Lista de outros lugares onde há cópia dele. |
| `nomeSugerido` | Sugestão ao dar nome novo à pasta. |
| `acoes` | Botões. Cada um tem `nome` e **um** destes: `comando` (terminal), `pagina` (abre um HTML num endereço local) ou `programa` (um .exe). Opcionais: `em` (subpasta), `precisa` (arquivo que tem de existir), `obs`. |
| `temMudancasMinhas` | `true` num projeto de terceiros em que há trabalho seu. |
| `naoMedir` | `true` para não medir o tamanho (pastas enormes). |
| `copia` | Fixa a situação à mão: `{ "estado": "sem", "rotulo": "Sem Git", "texto": "..." }`. Estados: `sem`, `falta`, `ok`, `terceiro`. |
| `editadoEm`, `tamanhoMB` | Só para pastas que o app não lê (as do WSL). |

Opcional, ao lado de `"projetos"`: `"raiz": "C:/Projetos"`. Com ela, `"pasta": "meu-app"` quer dizer `C:/Projetos/meu-app`.

As categorias aparecem no menu na mesma ordem em que estão no arquivo. `Terceiros` é a única com regra própria: o que está nela não conta como "sem cópia", porque dá para baixar de novo.

Os tamanhos da lista e da tela **Espaço** são medidos pelo app: ao abrir pela primeira vez, a cada 6 horas e no botão de atualizar. Se um projeto está dentro de outro, a tela Espaço conta cada arquivo uma vez só.

Se o arquivo ficar com erro, o app mostra a linha do erro e continua com a última versão boa.

## Outros arquivos

- `nomes.json`: nomes novos que você escolheu. `remover.json`: projetos marcados para remover. O app só guarda as escolhas; não renomeia nem apaga pastas.
- `config.json`: ajustes do app. `cache.json`, `github.json`, `midia\`, `tela\`: feitos pelo app; podem ser apagados com ele fechado.

## Programas opcionais

- **Git**: mostra se cada projeto tem cópia e o que falta enviar.
- **GitHub CLI** (`gh`, com login feito): mostra os dados dos projetos que só existem no GitHub.
- **ffmpeg**: reduz as imagens e tira uma foto dos vídeos. Sem ele, o app usa as imagens originais.
