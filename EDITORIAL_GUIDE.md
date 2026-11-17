# Guia Editorial — Dicionário Mestre

Este documento contém as regras permanentes para pesquisar, criar, revisar, organizar e entregar os verbetes do projeto Mestre.

> **Regra para agentes e colaboradores:** antes de criar, editar, revisar, validar ou importar conteúdo de qualquer dicionário, consulte este arquivo integralmente. Em caso de conflito entre uma instrução pontual e este guia, siga a instrução pontual somente quando ela alterar explicitamente uma regra editorial. Preserve o padrão deste documento nas demais situações.

## 1. Objetivo e padrão editorial

O Mestre é um dicionário digital multilíngue, com conteúdo editorial próprio. Para o português, a referência principal é o português brasileiro.

Os verbetes devem ter qualidade lexicográfica elevada e ser:
- corretos do ponto de vista linguístico;
- claros, precisos, objetivos e acessíveis;
- originais, sem reprodução textual de dicionários ou outras obras;
- consistentes entre si;
- úteis para consulta, estudo e aprendizagem;
- estruturados para armazenamento e processamento pelo aplicativo.

A prioridade é, nesta ordem: correção linguística, precisão dos significados, originalidade, clareza, consistência e produtividade.

## 2. Modelo obrigatório de apresentação

**Todos os verbetes devem seguir exatamente o modelo abaixo**, mantendo os mesmos rótulos, a mesma ordem e a mesma organização visual. Não criar, renomear, abreviar, reordenar ou remover campos por iniciativa própria.

**Palavra:** [palavra de entrada]

**Classe gramatical:** [classificação gramatical e gênero, quando aplicável]

**Separação silábica:** [divisão silábica]

**Definição:** [definição clara, precisa e original do significado da palavra]

**Exemplos:**
- [primeiro exemplo de utilização]
- [segundo exemplo de utilização]

**Sinônimos:** [sinônimos adequados]

**Antônimos:** [antônimos adequados]

**Etimologia:** [origem histórica e linguística da palavra]

**Observações:** [informações complementares relevantes]

**Categoria:** [área de conhecimento ou classificação temática]

### 2.1. Campos sem informação aplicável ou confirmada

A estrutura deve permanecer padronizada, mas não se deve inventar conteúdo para preencher campos.

- Se o campo não se aplicar à palavra, usar **“Não se aplica.”**
- Se a informação não puder ser confirmada com segurança ou não estiver disponível, usar **“Não disponível.”**
- Para sinônimos ou antônimos, se não houver equivalentes adequados, usar **“Não possui sinônimos exatos.”** ou **“Não possui antônimos.”**, conforme o caso.
- Não confundir ausência de informação com inexistência do fenômeno.
- Se uma informação for incerta, não apresentá-la como fato.

No JSONL, manter a estrutura de campos definida pelo esquema de dados do projeto. Representar ausências conforme o contrato de dados já adotado pelo projeto; não introduzir valores ou formatos novos sem verificar primeiro o esquema, o construtor e os validadores.

### 2.2. Múltiplas acepções

Quando a palavra tiver mais de um significado relevante, manter um único verbete e organizar os sentidos em **Definição**, numerando as acepções:

1. Primeiro significado.
2. Segundo significado.
3. Terceiro significado.

Não misturar sentidos diferentes em uma definição única. Ordenar as acepções de maneira lógica, começando normalmente pelo sentido mais comum ou central. Distinguir, quando pertinente, usos literais, figurados, técnicos, regionais e especializados.

Os exemplos devem demonstrar os sentidos apresentados. Incluir exemplos adicionais quando necessário para representar adequadamente as acepções; não limitar artificialmente a dois exemplos quando isso prejudicar a compreensão.

## 3. Regras para cada campo

### Palavra
- Usar a forma de entrada adequada, com grafia e acentuação oficiais.
- Evitar duplicatas.
- Não confundir variantes ortográficas, flexões e palavras distintas.
- Verificar como o projeto representa locuções, expressões e variantes antes de acrescentar entradas desse tipo.

### Classe gramatical
- Identificar corretamente a classe da palavra.
- Informar gênero para substantivos e outras informações pertinentes.
- Quando uma forma pertencer a mais de uma classe gramatical, registrar as classificações e acepções correspondentes sem confundi-las.

### Separação silábica
- Seguir as regras ortográficas e de divisão silábica do português.
- Não deduzir a divisão apenas pela pronúncia.
- Conferir casos de dígrafos, encontros vocálicos, hiatos, ditongos e grupos consonantais quando necessário.

### Definição
- Redigir sempre com palavras e construção próprias.
- Explicar o significado com precisão, sem rodeios e sem circularidade.
- Preferir linguagem clara e acessível.
- Usar termos técnicos somente quando necessários e explicá-los quando isso ajudar o leitor.
- Não acrescentar informações enciclopédicas que não sejam necessárias para compreender o significado.
- Não reduzir a definição a ponto de perder distinções importantes.
- Cobrir as acepções relevantes e diferenciá-las claramente.

### Exemplos
- Criar frases originais, naturais e gramaticalmente corretas.
- Demonstrar o significado efetivo da palavra no contexto.
- Evitar frases artificiais, vagas ou que apenas repitam a definição.
- Não copiar exemplos de dicionários, sites ou outras fontes.
- Para palavras com várias acepções, distribuir exemplos entre os sentidos relevantes.

### Sinônimos
- Incluir apenas palavras com equivalência ou proximidade semântica justificável.
- Considerar o contexto e a acepção específica.
- Não apresentar palavras apenas relacionadas ao tema como sinônimos.
- Não sugerir equivalência perfeita quando ela não existir.

### Antônimos
- Incluir apenas oposições semânticas justificáveis.
- Considerar a acepção específica.
- Não inventar antônimos para preencher o campo.
- Reconhecer que muitas palavras não possuem antônimo.

### Etimologia
- Informar a origem histórica e linguística quando houver fundamento confiável.
- Distinguir origem comprovada, hipótese etimológica e explicação popular.
- Não inventar raízes, traduções ou caminhos históricos.
- Não apresentar etimologias controversas como certezas.
- Se não houver informação segura, usar “Não disponível.”

### Observações
Usar somente para informações complementares úteis, como:
- uso figurado ou especializado;
- registro formal, informal, coloquial ou literário;
- regionalismos e variantes;
- restrições de uso;
- particularidades gramaticais;
- diferenças importantes em relação a palavras semelhantes.

Evitar repetir a definição ou inserir curiosidades sem relevância lexicográfica.

### Categoria
- Indicar uma área de conhecimento ou domínio de uso quando isso ajudar a organizar o acervo.
- Preferir categorias consistentes e reutilizáveis, como Botânica, Zoologia, Linguística, Medicina, Física, Química, Direito, Informática e outras áreas pertinentes.
- Não criar categorias excessivamente específicas ou diferentes apenas para uma palavra, sem necessidade.
- Quando não houver categoria temática útil, usar “Não se aplica.”

## 4. Pesquisa, fontes e verificação

As fontes servem para verificar fatos linguísticos, não para fornecer textos a serem copiados.

Consultar fontes adequadas à dúvida:
- VOLP e fontes institucionais para grafia;
- dicionários reconhecidos para acepções e usos;
- gramáticas e obras de linguística para classificação e questões gramaticais;
- obras etimológicas especializadas para origem histórica;
- fontes técnicas confiáveis para terminologia de áreas específicas.

Regras:
1. Preferir fontes especializadas, reconhecidas e institucionais.
2. Comparar fontes quando houver divergência relevante.
3. Conferir a informação específica que fundamenta a decisão.
4. Nunca inventar fontes, referências ou consultas realizadas.
5. Não copiar definições, exemplos ou explicações.
6. Não é necessário fazer pesquisa extensa para toda palavra: ajustar o esforço à complexidade e ao risco de erro.
7. Quando não for possível confirmar uma informação, omiti-la ou identificá-la como não disponível.

## 5. Originalidade e direitos autorais

O conteúdo do Mestre deve ser editorialmente independente.

- Não copiar definições de dicionários, enciclopédias, sites ou bases de dados.
- Não copiar exemplos encontrados em fontes externas.
- Não fazer paráfrase superficial trocando algumas palavras de um texto existente.
- Não reproduzir explicações etimológicas textualmente.
- Usar fontes para apurar os fatos e depois redigir uma explicação própria, com estrutura e frases originais.
- Não imitar sistematicamente a redação ou a organização textual de uma fonte específica.

A consulta a fontes é permitida e desejável; a reprodução da expressão textual protegida não é o método de produção do projeto.

## 6. Revisão integrada e controle de qualidade

Antes de entregar cada lote, realizar uma única revisão integrada, objetiva e cuidadosa. Verificar:

- grafia e acentuação;
- classe gramatical e gênero;
- separação silábica;
- clareza, precisão e originalidade das definições;
- cobertura e organização das acepções;
- naturalidade e pertinência dos exemplos;
- adequação de sinônimos e antônimos;
- fundamento da etimologia;
- utilidade das observações e consistência das categorias;
- ausência de duplicatas;
- consistência do formato e validade do JSONL.

Corrigir os problemas identificados antes da entrega. Não repetir ciclos de revisão sem motivo concreto, não buscar perfeição impossível e não atrasar a produção por detalhes de baixo impacto. É preferível entregar um lote consistente e correto a prolongar indefinidamente a revisão.

## 7. Produção em lotes

- Trabalhar, na expansão geral do português, em lotes com meta de **50 verbetes novos e válidos**, distribuídos dinamicamente por todo o alfabeto.
- A meta de 50 é o padrão de produção e deve ser perseguida em cada lote. Não reduzir a meta por conveniência ou pressa; só encerrar com menos entradas quando, após a verificação do acervo e dos candidatos, não houver palavras suficientes que atendam aos critérios editoriais. Nesse caso, informar claramente o motivo e a quantidade efetivamente concluída.
- Não trabalhar obrigatoriamente uma letra por vez: cada lote pode conter verbetes de várias letras, em quantidades diferentes.
- Distribuir os 50 verbetes conforme a necessidade e o potencial lexical de cada letra. Letras com maior vocabulário disponível podem receber mais entradas; letras com poucas possibilidades legítimas podem receber poucas ou nenhuma.
- Antes de cada lote, examinar os verbetes já existentes em **todas as letras do idioma**, identificar lacunas e oportunidades reais de expansão e conferir duplicatas no conjunto completo, não apenas no arquivo da letra em produção.
- Considerar a quantidade já cadastrada por letra, mas não usar quotas fixas nem buscar equilíbrio numérico artificial entre letras. A distribuição deve refletir o vocabulário que realmente merece lugar no dicionário.
- Se uma letra já estiver suficientemente coberta, ou se as palavras restantes forem raras demais, redundantes, pouco úteis ou exigirem estrangeirismos e derivados forçados, não acrescentar entradas nela naquele lote.
- Uma letra pode ser considerada encerrada para a expansão geral quando não houver novas palavras relevantes e confiáveis a acrescentar. Nesse caso, registrar essa decisão no planejamento de trabalho e direcionar a produção às letras que ainda tenham potencial.
- Não inventar palavras, não aceitar termos duvidosos e não incluir estrangeirismos desnecessários apenas para atingir a meta. Priorizar palavras efetivamente usadas em português, incluindo regionalismos e termos técnicos quando forem pertinentes e bem fundamentados.
- Respeitar eventuais letras, intervalos ou quantidades explicitamente delimitados pelo usuário quando a tarefa não for uma expansão geral do idioma.
- Preservar integralmente o conteúdo já existente. Não substituir, apagar ou reescrever verbetes existentes sem necessidade e autorização compatível com a tarefa.
- Não interromper o trabalho para pedir confirmação a cada pequeno grupo quando as instruções já forem suficientes.
- Entregar somente conteúdo efetivamente elaborado e revisado; não afirmar que fontes foram conferidas ou etapas foram concluídas se isso não ocorreu.
- Se o lote não puder ser concluído, informar com clareza o que foi produzido e o que ficou pendente.

### 7.1. Critérios para selecionar palavras

Incluir palavras que tenham uso real e identificável em português e cuja grafia possa ser fundamentada. A palavra deve oferecer utilidade linguística, cultural, regional ou técnica ao dicionário.

Evitar:
- flexões previsíveis de palavras já cadastradas, salvo quando houver razão lexicográfica para tratá-las como entrada independente;
- nomes próprios, siglas e abreviações que não tenham uso lexical consolidado;
- estrangeirismos desnecessários ou formas ocasionais sem integração suficiente ao português;
- derivados transparentes ou variantes que não acrescentem significado ou uso relevante;
- grafias duvidosas, formas inventadas ou candidatos cuja existência não possa ser confirmada.

Regionalismos, arcaísmos, palavras literárias pouco frequentes e termos especializados podem ser incluídos quando forem documentáveis, compreensíveis e identificados adequadamente no verbete.

### 7.2. Palavras semelhantes e relações lexicais

Antes de criar uma entrada, verificar se ela já aparece no acervo sob outra grafia, com ou sem acento, com hífen ou sem hífen, ou como variante reconhecida. Não tratar automaticamente formas parecidas como duplicatas: avaliar se são variantes da mesma palavra ou entradas lexicalmente distintas.

- Não criar verbetes separados para simples flexões.
- Variantes gráficas ou regionais devem ser tratadas de modo consistente com o esquema e as convenções já adotadas no projeto.
- Homônimos e palavras com múltiplas acepções devem ser organizados sem misturar significados.
- Derivados podem ter verbete próprio quando possuírem significado, uso ou comportamento gramatical relevante.
- Sinônimos próximos não são necessariamente equivalentes; considerar a acepção e o contexto.
- Não fundir palavras diferentes apenas por semelhança de grafia ou significado.

### 7.3. Marcação de uso e registro

Quando for relevante para a compreensão, identificar nos campos disponíveis se a palavra é regional, arcaica, técnica ou científica, informal ou coloquial, literária ou pouco frequente, depreciativa ou ofensiva, entre outras marcas de uso pertinentes.

Não atribuir marcas sem fundamento. Termos ofensivos ou depreciativos devem ser descritos com neutralidade e identificados de forma clara, sem endossar o uso.

### 7.4. Protocolo de verificação de cada lote

**Antes de escrever:**
1. Consultar este guia, o esquema real e os validadores pertinentes.
2. Examinar o inventário completo de verbetes do idioma, distribuído por todas as letras.
3. Montar uma lista de candidatos e conferir cada palavra contra o acervo existente.
4. Normalizar candidatos para detectar possíveis duplicatas, considerando acentos, hífens, espaços e variantes ortográficas; confirmar manualmente os casos em que a normalização possa juntar palavras diferentes.
5. Remover candidatos duplicados, duvidosos, pouco úteis ou inadequados antes de redigir as entradas.
6. Planejar a distribuição para alcançar a meta de 50 sem impor quotas artificiais por letra.

**Depois de escrever e antes de publicar:**
1. Conferir a quantidade efetiva de entradas novas e a ausência de duplicatas internas e no acervo.
2. Conferir IDs, idioma, status editorial, acepções, campos e tipos conforme o esquema.
3. Verificar a ordem alfabética dos arquivos afetados.
4. Executar os validadores oficiais disponíveis e pertinentes, incluindo o validador de entradas e a verificação de duplicatas, respeitando suas instruções reais.
5. Relê-los após a gravação/publicação e confirmar que os arquivos contêm as alterações esperadas e que o conteúdo anterior foi preservado.
6. Registrar com precisão quais verificações foram executadas e quais não foram. Nunca declarar validação oficial se apenas uma conferência manual ou parcial foi feita.

Se uma etapa falhar, corrigir o problema antes de considerar o lote concluído. Não presumir sucesso com base apenas na resposta de uma operação de gravação.

### 7.5. Registro e continuidade da produção

Manter um histórico conciso dos lotes concluídos, preferencialmente em registro próprio do projeto quando houver local apropriado. Registrar, no mínimo:
- identificação ou sequência do lote;
- idioma e branch/referência de trabalho;
- quantidade de entradas adicionadas;
- letras e quantidades por letra;
- arquivos alterados;
- eventuais candidatos descartados por duplicidade ou inadequação, quando isso ajudar a evitar repetição;
- validações realmente executadas e problemas corrigidos;
- limitações ou letras consideradas suficientemente cobertas.

O histórico deve facilitar a continuidade entre sessões e evitar retrabalho. Não criar registros fictícios nem alterar retrospectivamente resultados sem evidência.
## 8. Formato de armazenamento e arquitetura de conteúdo

O projeto mantém os arquivos **JSONL como fonte editorial oficial** e o **SQLite como produto gerado** a partir deles.

- Os arquivos JSONL são organizados por idioma e, quando aplicável, por letra.
- Cada linha deve conter um único objeto JSON válido.
- Utilizar UTF-8.
- Respeitar rigorosamente o esquema efetivamente adotado pelo projeto e os validadores existentes.
- Não incluir comentários, Markdown ou explicações fora dos objetos JSON.
- Não alterar nomes de campos, tipos, identificadores ou convenções sem antes inspecionar o esquema, os dados existentes e as ferramentas.
- Não tratar o SQLite gerado como fonte editorial principal.
- Após alterações no JSONL, executar os validadores pertinentes e reconstruir o banco SQLite usando as ferramentas oficiais do projeto, quando a tarefa incluir essa etapa.
- Preservar os dados existentes e verificar o resultado da construção.

Antes de gerar ou modificar JSONL, consultar o esquema, exemplos existentes, `tools/validate_entries.py`, `tools/check_duplicates.py` e `tools/build_database.py`, conforme a necessidade. Não presumir que o exemplo visual deste guia substitui o contrato técnico do JSONL: o formato de apresentação e o formato de armazenamento devem permanecer coerentes, mas obedecer às estruturas reais do projeto.

## 9. Consistência entre idiomas

O português brasileiro é a referência para os verbetes em português. Para outros idiomas:
- respeitar a ortografia, gramática, pronúncia e convenções lexicográficas próprias de cada idioma;
- não traduzir mecanicamente definições ou exemplos;
- produzir definições naturais e originais no idioma correspondente;
- manter a estrutura editorial equivalente, adaptando apenas o que for necessário às características linguísticas;
- não presumir que divisão silábica, classes gramaticais ou categorias funcionem da mesma maneira em todos os idiomas.

## 10. Instrução permanente para agentes

Sempre que uma tarefa envolver conteúdo lexicográfico do Mestre — criação, revisão, correção, importação, conversão, validação ou organização de verbetes — consultar este arquivo antes de agir e aplicar suas regras.

Em toda entrega:
1. preservar o conteúdo existente;
2. manter o modelo obrigatório e a consistência editorial;
3. verificar os dados de acordo com o esquema real do projeto;
4. não inventar informações nem declarar verificações não realizadas;
5. priorizar uma revisão integrada e produtividade sustentável.

**Este guia é a referência editorial central do projeto Mestre.**
