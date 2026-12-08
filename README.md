# Facilyt Rust

Crie um instalador gráfico para distribuir seu aplicativo no Linux. O Facilyt empacota binários, imagens, modelos e outros arquivos em um único executável. Quem recebe o instalador escolhe a pasta, decide se quer um atalho no menu de aplicativos e pode abrir o programa ao final.

## Por que usar

- **Distribuição simples.** Um manifesto e uma pasta com o build bastam. O Facilyt pode ser usado em pipelines de release e não precisa virar dependência do aplicativo.
- **Instalação na conta do usuário.** Os arquivos vão para a pasta escolhida. A instalação funciona offline, sem `sudo` e sem exigir Rust na máquina de destino.
- **Uso pela janela ou por comando.** O AppImage abre um formulário de empacotamento. O comando `pack` faz a mesma tarefa em scripts.
- **Proteção dos arquivos existentes.** O instalador extrai primeiro para uma pasta temporária e exige um destino novo, inclusive se outra instalação já estiver em andamento.

## Começar

O AppImage publicado é para Linux x86_64 com glibc 2.39 ou superior. Baixe o [AppImage do Facilyt Rust](https://github.com/RafaelProfMgz/facilyt_rust/releases/latest), dê permissão de execução e abra o arquivo.

```bash
chmod +x Facilyt-Rust-x86_64.AppImage
./Facilyt-Rust-x86_64.AppImage
```

Use `APPIMAGE_EXTRACT_AND_RUN=1 ./Facilyt-Rust-x86_64.AppImage` em ambientes sem FUSE. Para compilar a ferramenta, use `cargo build --release --locked` no Linux. O binário resultante fica em `target/release/facilyt-rust`.

## Empacotar um aplicativo

1. Compile seu aplicativo para o Linux e coloque os binários e recursos em `distribuicao/`. Garanta que o executável principal tenha permissão de execução.
2. Crie o arquivo `instalador.json` fora da pasta que será empacotada. Use um ID estável. Os caminhos de `executable` e `icon` são relativos a `distribuicao/`. O campo `icon` é opcional.
3. Selecione o manifesto, a pasta de arquivos e um destino no Facilyt. Clique em **Gerar instalador**. O destino do arquivo precisa ficar fora de `distribuicao/`.

```json
{
  "id": "com.exemplo.meu-app",
  "name": "Meu aplicativo",
  "version": "1.0.0",
  "executable": "meu-app",
  "icon": "logo.png"
}
```

Os mesmos passos por linha de comando, executados na pasta do projeto:

```bash
./Facilyt-Rust-x86_64.AppImage pack instalador.json distribuicao Instalar-Meu-App.run
tar -cf meu-app-instalador-linux-x86_64.tar Instalar-Meu-App.run
```

O `.tar` mantém a permissão de execução no download. A pessoa extrai e abre o `.run`. A pasta sugerida é `$XDG_DATA_HOME/<id>` ou `~/.local/share/<id>`. A janela usa o ambiente gráfico do Linux, e as bibliotecas exigidas pelo seu aplicativo continuam sendo necessárias. Gere e teste o pacote na arquitetura e nas distribuições que pretende atender.

O assistente faz instalações novas. Para remover uma instalação, guarde os dados que deseja manter, remova a pasta escolhida e, se tiver criado o atalho, remova `applications/<id>.desktop` do diretório de dados da sua conta.

## Gerar os AppImages

O script de empacotamento usa o [AppImageTool oficial](https://github.com/AppImage/appimagetool). Informe seu caminho por `APPIMAGETOOL` ou disponibilize-o no `PATH`.

```bash
cargo build --release --locked
./scripts/build-appimage.sh facilyt target/release/facilyt-rust dist/Facilyt-Rust-x86_64.AppImage
./scripts/build-appimage.sh narrar /caminho/para/narrar dist/Narrar-x86_64.AppImage
```

O segundo comando recebe a pasta de distribuição gerada pelo `build.sh` do [Narrar v0.4.0](https://github.com/RafaelProfMgz/conversor_texto_audio/releases/tag/v0.4.0). Use uma distribuição de build compatível com os sistemas de destino. O AppImage do Narrar abre a interface gráfica por padrão e aceita `--cli` seguido dos argumentos do comando de terminal. Na primeira abertura, ele prepara os arquivos de trabalho em `$XDG_DATA_HOME/narrar-appimage` ou `~/.local/share/narrar-appimage`, onde ficam entradas, configurações e áudios gerados. A geração de MP3 requer FFmpeg no sistema.

## Licença

MIT. O assistente de instalação foi extraído do [projeto Narrar](https://github.com/RafaelProfMgz/conversor_texto_audio). A atribuição original está em [LICENSE.installer](LICENSE.installer).
