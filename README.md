# Image Metadata Stripper

![Rust](https://img.shields.io/badge/rust-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white)
![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)

Uma ferramenta CLI em Rust para remover metadados EXIF e outras informações de imagens JPEG e PNG, preservando a qualidade visual.

## Características

- Remove metadados EXIF de arquivos JPEG e PNG
- Processamento em lote de diretórios
- Suporte a varredura recursiva
- Indicador de progresso visual
- Preserva a qualidade da imagem
- Opção de backup dos arquivos originais
- Multi-plataforma (Linux, Windows, macOS)
- Suporte a Docker

## Instalação

### Usando Cargo

```bash
cargo install --path .
```

### Usando Make

```bash
make install
```

### Usando Docker

```bash
docker build -t image-metadata-stripper:latest .
```

### Binário Pré-compilado

Baixe o binário mais recente da página de [Releases](https://github.com/yourusername/image-metadata-stripper/releases).

## Uso

### Comandos Básicos

```bash
# Processar um único arquivo
image-metadata-stripper --input foto.jpg --output foto_limpa.jpg

# Processar um diretório
image-metadata-stripper --input ./imagens --output ./saida

# Processar recursivamente
image-metadata-stripper --input ./imagens --output ./saida --recursive

# Preservar arquivos originais (criar backup)
image-metadata-stripper --input ./imagens --output ./saida --preserve

# Saída detalhada
image-metadata-stripper --input ./imagens --output ./saida --verbose
```

### Flags Disponíveis

- `-i, --input <PATH>`: Arquivo ou diretório de entrada (obrigatório)
- `-o, --output <PATH>`: Diretório de saída (opcional, sobrescreve se não especificado)
- `-r, --recursive`: Processar diretórios recursivamente
- `-p, --preserve`: Preservar arquivos originais criando backups
- `-v, --verbose`: Saída detalhada
- `-h, --help`: Mostrar ajuda

### Exemplos

#### Processar todas as imagens em um diretório

```bash
image-metadata-stripper -i ./fotos -o ./fotos_limpas -r
```

#### Sobrescrever arquivos originais

```bash
image-metadata-stripper -i ./fotos -r
```

#### Processar com backup

```bash
image-metadata-stripper -i ./fotos -r --preserve
```

### Usando Docker

```bash
# Build da imagem
docker build -t image-metadata-stripper:latest .

# Executar
docker run --rm \
  -v $(pwd)/imagens:/images \
  -v $(pwd)/saida:/output \
  image-metadata-stripper:latest \
  --input /images --output /output --recursive
```

### Usando Make

```bash
# Build
make build          # Debug
make release        # Release otimizado

# Testes
make test           # Executar testes
make test-verbose   # Testes com saída detalhada

# Qualidade de código
make fmt            # Formatar código
make clippy         # Lint com clippy
make check          # Executar todos os checks

# Instalação
make install        # Instalar binário no sistema
make uninstall      # Desinstalar

# Docker
make docker-build   # Build da imagem Docker
make docker-run     # Executar container

# Ajuda
make help           # Mostrar todos os comandos
```

## Formatos Suportados

- **JPEG** (.jpg, .jpeg)
- **PNG** (.png)

## Como Funciona

### JPEG
O stripper recarrega a imagem usando a biblioteca `image` e a salva novamente sem incluir os metadados EXIF. Isso garante que:
- A qualidade visual seja preservada
- Todos os metadados EXIF sejam removidos
- A imagem permaneça válida e compatível

### PNG
Para arquivos PNG, o stripper:
1. Lê os chunks do arquivo PNG
2. Remove chunks de metadados (tEXt, zTXt, iTXt, eXIf, tIME, pHYs, etc.)
3. Preserva apenas chunks críticos (IHDR, PLTE, IDAT, IEND) e chunks essenciais (tRNS, gAMA, cHRM, sRGB)
4. Reescreve o arquivo sem os metadados

## Desenvolvimento

### Pré-requisitos

- Rust 1.70 ou superior
- Cargo

### Construir do Código Fonte

```bash
git clone https://github.com/yourusername/image-metadata-stripper.git
cd image-metadata-stripper
cargo build --release
```

### Executar Testes

```bash
cargo test
```

### Lint e Formatação

```bash
cargo fmt
cargo clippy
```

## Dependências

- **kamadak-exif**: Leitura de metadados EXIF
- **clap**: Parser de argumentos CLI
- **walkdir**: Iteração recursiva de diretórios
- **image**: Processamento de imagens
- **anyhow**: Tratamento de erros
- **indicatif**: Barras de progresso
- **rayon**: Processamento paralelo

## Performance

O stripper foi otimizado para:
- Processamento rápido de grandes lotes de imagens
- Baixo uso de memória
- Build otimizado com LTO (Link Time Optimization)

## Estrutura do Projeto

```
image-metadata-stripper/
├── src/
│   ├── main.rs           # CLI e lógica principal
│   └── stripper.rs       # Lógica de remoção de metadados
├── .github/
│   └── workflows/
│       └── ci.yml        # CI/CD com GitHub Actions
├── Cargo.toml            # Dependências e configuração
├── Makefile              # Comandos de build e deploy
├── Dockerfile            # Imagem Docker
├── .gitignore            # Arquivos ignorados
├── .env.example          # Exemplo de variáveis de ambiente
├── LICENSE               # Licença MIT
└── README.md             # Este arquivo
```

## Contribuindo

Contribuições são bem-vindas! Por favor:

1. Fork o projeto
2. Crie uma branch para sua feature (`git checkout -b feature/AmazingFeature`)
3. Commit suas mudanças (`git commit -m 'Add some AmazingFeature'`)
4. Push para a branch (`git push origin feature/AmazingFeature`)
5. Abra um Pull Request

## Licença

Este projeto está licenciado sob a Licença MIT - veja o arquivo [LICENSE](LICENSE) para detalhes.

## Autor

Seu Nome - [@seutwitter](https://twitter.com/seutwitter)

## Agradecimentos

- [kamadak-exif](https://github.com/kamadak/exif-rs) - Biblioteca EXIF
- [clap](https://github.com/clap-rs/clap) - Parser CLI
- [image](https://github.com/image-rs/image) - Processamento de imagens

## Roadmap

- [ ] Suporte a mais formatos (TIFF, WebP, HEIC)
- [ ] GUI opcional
- [ ] Remoção seletiva de metadados
- [ ] API REST
- [ ] Integração com serviços cloud
- [ ] Processamento paralelo com rayon
- [ ] Compressão adicional

## FAQ

### A qualidade da imagem é afetada?
Não, a ferramenta preserva a qualidade visual da imagem. Apenas os metadados são removidos.

### Os arquivos originais são modificados?
Por padrão, sim. Use a flag `--preserve` para criar backups automáticos.

### Quais metadados são removidos?
Todos os metadados EXIF incluindo: localização GPS, data/hora, modelo da câmera, configurações, etc.

### É seguro para uso em produção?
Sim, a ferramenta é estável e testada. Sempre recomendamos fazer backups antes de processar arquivos importantes.

## Suporte

Para bugs, questões ou sugestões, por favor abra uma [issue](https://github.com/yourusername/image-metadata-stripper/issues).
