#!/usr/bin/env python3
"""Lote 003 — enriquece verbetes de 1 acepção com uma segunda acepção distinta.

Segue o EDITORIAL_GUIDE.md:
  - preserva ID do verbete, status, sílabas, notas, etimologia e a acepção 1 intacta;
  - acrescenta acepção nova no fim da lista `senses`, com ID `<id-verbete>-2`;
  - cada acepção nova traz definição original, 2 exemplos originais,
    sinônimos e antônimos por acepção;
  - não inventa acepções: só entram usos atestados e de baixo risco.

Uso: python3 apply_lote_003.py
"""
import json
import glob
import sys

# id normalizado do verbete -> acepção nova
NEW_SENSES = {
    "pt-BR-lacuna": {
        "definition": "Pequena abertura ou espaço vazio no interior de um tecido, órgão ou estrutura.",
        "examples": [
            "O exame mostrou pequenas lacunas no tecido ósseo.",
            "Entre as células, as lacunas são preenchidas por líquido."
        ],
        "synonyms": ["cavidade", "abertura", "orifício"],
        "antonyms": [],
    },
    "pt-BR-aclimatar": {
        "definition": "Adaptar-se a um novo ambiente, contexto ou situação, adquirindo familiaridade com ele.",
        "examples": [
            "Levou meses para se aclimatar à rotina da empresa.",
            "Os recém-chegados precisaram de tempo para se aclimatar ao bairro."
        ],
        "synonyms": ["adaptar-se", "ambientar-se", "ajustar-se"],
        "antonyms": [],
    },
    "pt-BR-acalentar": {
        "definition": "Embalar ou ninar, sobretudo uma criança, com movimentos suaves ou canto.",
        "examples": [
            "A mãe acalentava o bebê até ele adormecer.",
            "Ao som da cantiga, acalentou o filho no colo."
        ],
        "synonyms": ["ninar", "embalar", "adormecer"],
        "antonyms": ["despertar"],
    },
    "pt-BR-adagio": {
        "definition": "(Música) Indicação de andamento lento e solene; composição ou movimento executado nesse andamento.",
        "examples": [
            "O segundo movimento é um adágio de rara beleza.",
            "A orquestra executou um adágio antes do finale."
        ],
        "synonyms": [],
        "antonyms": [],
    },
    "pt-BR-aguilhao": {
        "definition": "Aquilo que estimula ou impulsiona; incentivo, incitação.",
        "examples": [
            "A necessidade foi o aguilhão que o levou a estudar.",
            "O desejo de reconhecimento servia de aguilhão à equipe."
        ],
        "synonyms": ["estímulo", "incentivo", "incitação", "espora"],
        "antonyms": ["desestímulo"],
    },
    "pt-BR-alicerce": {
        "definition": "Fundamento em que se apoia uma ideia, instituição ou relação.",
        "examples": [
            "A confiança é o alicerce de qualquer parceria duradoura.",
            "A educação pública constitui alicerce da cidadania."
        ],
        "synonyms": ["fundamento", "base", "pilar"],
        "antonyms": [],
    },
    "pt-BR-balbuciar": {
        "definition": "Pronunciar as primeiras palavras ou sílabas, como fazem as crianças pequenas.",
        "examples": [
            "O bebê começou a balbuciar as primeiras sílabas.",
            "Antes dos dois anos, ela já balbuciava palavras soltas."
        ],
        "synonyms": [],
        "antonyms": [],
    },
    "pt-BR-baldio": {
        "definition": "Que não produz resultado útil; vão, inútil.",
        "examples": [
            "Foi baldio todo o esforço para convencê-lo.",
            "A espera revelou-se baldia."
        ],
        "synonyms": ["inútil", "vão", "inócuo"],
        "antonyms": ["proveitoso", "eficaz"],
    },
    "pt-BR-baluarte": {
        "definition": "Pessoa ou instituição que defende e protege determinada causa ou valor.",
        "examples": [
            "O jornal tornou-se baluarte da liberdade de expressão.",
            "A universidade atuou como baluarte da pesquisa científica."
        ],
        "synonyms": ["defensor", "bastião", "guardião"],
        "antonyms": [],
    },
    "pt-BR-catedra": {
        "definition": "(Religião) Cadeira do bispo em sua catedral; sede e autoridade episcopal.",
        "examples": [
            "O bispo sentou-se na cátedra para presidir a celebração.",
            "A cátedra de São Pedro é tomada como símbolo da autoridade papal."
        ],
        "synonyms": ["sé episcopal"],
        "antonyms": [],
    },
}


def main() -> int:
    applied, skipped, errors = [], [], []
    for path in sorted(glob.glob("dictionaries/pt-BR/entries/*.jsonl")):
        with open(path, encoding="utf-8") as fh:
            raw_lines = fh.readlines()
        changed = False
        out = []
        for raw in raw_lines:
            line = raw.strip()
            if not line:
                out.append(raw)
                continue
            try:
                entry = json.loads(line)
            except json.JSONDecodeError:
                out.append(raw)
                continue
            entry_id = entry.get("id", "")
            if entry_id not in NEW_SENSES:
                out.append(raw)
                continue
            sense_id = f"{entry_id}-2"
            senses = entry.get("senses", [])
            if any(s.get("id") == sense_id for s in senses):
                skipped.append(entry_id)
                out.append(raw)
                continue
            extra = NEW_SENSES[entry_id]
            senses.append({
                "id": sense_id,
                "definition": extra["definition"],
                "examples": extra["examples"],
                "synonyms": extra["synonyms"],
                "antonyms": extra["antonyms"],
            })
            entry["senses"] = senses
            out.append(json.dumps(entry, ensure_ascii=False, separators=(",", ":")) + "\n")
            applied.append(entry_id)
            changed = True
        if changed:
            with open(path, "w", encoding="utf-8") as fh:
                fh.writelines(out)
    print(f"Enriquecidos: {len(applied)}")
    for e in applied:
        print(" +", e)
    if skipped:
        print(f"Já possuíam a acepção -2 (ignorados): {len(skipped)}")
    missing = [e for e in NEW_SENSES if e not in applied and e not in skipped]
    if missing:
        print("Não encontrados:", file=sys.stderr)
        for e in missing:
            print(" -", e, file=sys.stderr)
        errors = missing
    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main())