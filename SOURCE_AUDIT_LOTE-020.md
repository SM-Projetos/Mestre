# Registro editorial — lote 020 (pt-BR)

## Lote 020 — Etimologias fundadas (sexta leva)

- **Data do lote**: 2026-11-18
- **Branch de trabalho**: `conteudo/pt-br-lote-inicial-100`
- **Idioma**: pt-BR (português brasileiro)
- **Tipo de edição**: preenchimento do campo `etymology`.
- **Verbetes alterados**: 25 (202 → **227** verbetes com etimologia documentada)

## Critérios editoriais

- Apenas derivações gregas e latinas de alta confiança, atestadas nos dicionários etimológicos de referência.
- Destaques: `hierarquia` (hierós + archē), `hiato` (hiare, "abrir a boca"), `higiene` (Hygieia, deusa da saúde), `ideologia` (cunhado por Destutt de Tracy), `imortal` (in- + mortalis), `implacável` (in- + placabilis).

## Verbetes com etimologia acrescida (25)

glória, generalidade, germinação, germinar, gestão, gleba, híbrido, hierarquia, hiato, higiene, hospitaleiro, hospedar, humanidade, humanizar, idealismo, ideologia, ignorar, ilação, ilustração, imagem, imergir, imersão, imortal, impelir, implacável

## Regras aplicadas

- Apenas o campo `etymology.text` foi preenchido; demais campos preservados.
- Idempotência garantida pelo aplicador.

## Verificações executadas

- `python3 -m tools.validate_entries pt-BR` → OK · `python3 -m tools.check_duplicates pt-BR` → 0
- `python3 -m tools.build_database pt-BR` → banco reconstruído (1.403 verbetes, 33 expressões)
- `cargo test` → 42 testes verdes · Contagem: 202 → 227
