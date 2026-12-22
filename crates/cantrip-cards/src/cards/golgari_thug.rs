use cantrip_api::*;
use cantrip_mechanics::{dredge::dredge, effects, targets, triggers::THIS_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        effects::put_first_target_on_top_of_library,
        "When this creature dies, put target creature card from your graveyard on top of your library.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    // "Dredge 4 (If you would draw a card, you may mill four cards instead. If you do, return this card from your graveyard to
    // your hand.)" (CR 702.52a)
    replacements: &[dredge::<4>()],
    ..oracle::GOLGARI_THUG
};
