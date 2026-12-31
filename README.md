<p align="center"><img src="icones/icon.png" width="96" alt=""></p>
<h1 align="center">Omnia</h1>
<p align="center">Todos os seus projetos em um lugar. Ache, inicie e pare qualquer um deles, e veja quanto espaço cada um ocupa.</p>
<p align="center"><a href="https://github.com/fernandobelotto/omnia/releases/latest/download/Omnia-Setup.exe"><b>Baixar para Windows</b></a> · <a href="https://omnia-projetos.vercel.app">Site</a> · <a href="https://github.com/fernandobelotto/omnia/wiki">Wiki</a> · <a href="CHANGELOG.md">Novidades</a></p>

![Lista de projetos do Omnia, com tamanho, data e situação da cópia de cada um](docs/telas/lista.webp)

*Omnia* é "todas as coisas" em latim.

## O que ele faz

- **Inicia e para projetos** com um clique, com o terminal embutido e o botão de abrir no navegador.
- **Mostra o espaço em disco** de cada projeto, separando o que é seu do que é dependência ou arquivo gerado.
- **Ordena por data, nome ou tamanho**, nos dois sentidos, com busca e categorias.
- **Avisa o que não tem cópia**: projetos sem Git, só neste PC ou com commits que faltam enviar.
- **Lê a lista de um arquivo só.** Salvou o `projetos.json`, a tela muda na hora. Dá para editar à mão ou pedir para um agente de IA.
- **É leve.** Feito em Rust com Tauri. Ao fechar a janela, só um processo de cerca de 16 MB fica na bandeja.

O Omnia nunca procura projetos sozinho, nunca apaga pastas e não tem conta nem telemetria. Se você listar projetos do GitHub, ele usa o seu próprio GitHub CLI para buscar os dados deles.

## Telas

| Projeto aberto, rodando | Espaço em disco |
|---|---|
| ![Projeto aberto com o terminal embutido](docs/telas/projeto.webp) | ![Tela de espaço com discos, categorias e projetos](docs/telas/espaco.webp) |

Ele acompanha o tema claro ou escuro do Windows:

![Lista de projetos no tema claro](docs/telas/claro.webp)

<sub>Os projetos das imagens são fictícios.</sub>

## Instalar

1. Baixe o [`Omnia-Setup.exe`](https://github.com/fernandobelotto/omnia/releases/latest/download/Omnia-Setup.exe) e abra. Precisa de Windows 10 ou 11, 64 bits.
2. O instalador ainda não tem assinatura digital, então o Windows pode mostrar um aviso. Clique em **Mais informações** e em **Executar assim mesmo**. Se quiser conferir o arquivo antes, compare com o `SHA256SUMS.txt` da mesma versão.
3. Abra o Omnia e clique em **Abrir projetos.json**.

## Colocar um projeto na lista

```json
{
  "raiz": "C:/Projetos",
  "projetos": {
    "Apps/meu-app": {
      "nome": "Meu App",
      "tipo": "App web",
      "descricao": "O que ele faz, em uma frase.",
      "categoria": "Apps",
      "pasta": "meu-app",
      "acoes": [{ "nome": "Iniciar", "comando": "npm run dev" }]
    }
  }
}
```

Todos os campos estão em [docs/LEIA-ME.md](docs/LEIA-ME.md) e na [wiki](https://github.com/fernandobelotto/omnia/wiki).

> Os comandos em `acoes` rodam no seu PC com as suas permissões. Só use um `projetos.json` em que você confia.

## Compilar

Precisa do [Rust](https://rustup.rs) e das ferramentas de C++ do Visual Studio.

```powershell
cargo test --release
cargo build --release
```

O programa sai em `target\release\omnia.exe`. Para gerar o instalador: `npx @tauri-apps/cli@2 build`.

| Pasta | O que tem |
|---|---|
| `src` | O motor em Rust: lista, leitura das pastas, processos, bandeja |
| `tela` | A interface, em HTML, CSS e JavaScript puros |
| `site` | O site de apresentação |

## Versões

O projeto segue o [versionamento semântico](https://semver.org/lang/pt-BR/). Para publicar uma versão: mude `version` no `Cargo.toml`, descreva no `CHANGELOG.md` e envie uma tag `vX.Y.Z`. O GitHub testa, compila e publica o instalador.

A fonte da interface é a [Inter](https://rsms.me/inter/), sob a licença em `tela/inter-LICENCA.txt`.
