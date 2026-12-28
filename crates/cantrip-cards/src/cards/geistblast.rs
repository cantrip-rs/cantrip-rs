use cantrip_api::*;
use cantrip_mechanics::{copy, effects, targets};
use cantrip_oracle as oracle;

/// "Geistblast deals 2 damage to any target." (CR 120.3). The graveyard ability is an ordinary activated ability of the card in the
/// graveyard (CR 602.1a): its cost is mana and exiling this card, paid as it is put on the stack (CR 118.1), and it copies an
/// instant or sorcery spell its controller controls, which may get new targets (CR 707.10c).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target::<2>),
    abilities: &[ability(
        cost("{2}{U}").and(EXILE_THIS),
        copy::copy_target_spell,
        "{2}{U}, Exile this card from your graveyard: Copy target instant or sorcery spell you control. You may choose new targets for the copy.",
    )
    .from(ZoneKind::Graveyard)
    .targets(&[targets::INSTANT_OR_SORCERY_SPELL_YOU_CONTROL])],
    ..oracle::GEISTBLAST
};
