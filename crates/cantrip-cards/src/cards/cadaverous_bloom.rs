use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        exile_from_hand(1, targets::filters::any),
        add_one_bundle_of(&[ManaPool([0, 0, 2, 0, 0, 0]), ManaPool([0, 0, 0, 0, 2, 0])], 0),
        "Exile a card from your hand: Add {B}{B} or {G}{G}.",
    )],
    labels: &["Add {B}{B}", "Add {G}{G}"],
    ..oracle::CADAVEROUS_BLOOM
};
