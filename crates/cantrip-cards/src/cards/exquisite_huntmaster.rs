use cantrip_api::*;
use cantrip_mechanics::{encore, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_DIES, tokens::create_an_elf_warrior, "When this creature dies, create a 1/1 green Elf Warrior creature token."),
        encore::ability(
            mana("{4}{B}"),
            "Encore {4}{B} ({4}{B}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
        ),
    ],
    delayed: &[encore::SACRIFICE],
    ..oracle::EXQUISITE_HUNTMASTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELF_WARRIOR];
