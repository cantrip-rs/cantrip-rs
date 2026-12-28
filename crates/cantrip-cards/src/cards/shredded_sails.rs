use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Choose one —: Destroy target artifact. Shredded Sails deals 4 damage to target creature with flying." (CR 700.2)
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
    mode(effects::damage_first_target::<4>, "Shredded Sails deals 4 damage to target creature with flying.")
        .targets(&[targets::CREATURE_WITH_FLYING]),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::SHREDDED_SAILS
};
