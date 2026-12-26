use cantrip_api::*;
use cantrip_mechanics::{effects, exile_this_then_return_it_transformed, targets};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(effects::target_creature_gets::<2, 2>, "Target creature gets +2/+2 until end of turn.").targets(&[targets::CREATURE]),
    mode(effects::target_creature_gets::<-1, -1>, "Target creature gets -1/-1 until end of turn.").targets(&[targets::CREATURE]),
    mode(effects::gain_life_amount::<2>, "You gain 2 life."),
]);

const TEXT: &str = "I, II \u{2014} Choose one \u{2014} Target creature gets +2/+2 until end of turn; or target creature gets -1/-1 until end of turn; or you gain 2 life.";

pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP.and(life(1)),
        add(Mana::B).only_for(ManaRestriction::INSTANT_OR_SORCERY_SPELLS),
        "{T}, Pay 1 life: Add {B}. Spend this mana only to cast an instant or sorcery spell.",
    )],
    ..oracle::MEMORY_OF_TOSHIRO
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        modal_chapter(1, &MODAL, TEXT),
        modal_chapter(2, &MODAL, TEXT),
        chapter(3, exile_this_then_return_it_transformed, "III \u{2014} Exile this Saga, then return it to the battlefield transformed under your control."),
    ],
    back: Some(&BACK),
    ..oracle::LIFE_OF_TOSHIRO_UMEZAWA
};
