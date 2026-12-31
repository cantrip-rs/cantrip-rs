use cantrip_api::*;
use cantrip_mechanics::statics::loses_all_abilities_and_has_a_delayed_one;
use cantrip_oracle as oracle;

/// "All lands": every land on the battlefield, whoever controls it, as layers 1 to 5 made it (CR 613.1f).
fn all_lands(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Land)
}

pub static CARD: CardDef = CardDef {
    // One effect in layer 6 (CR 613.1f), the loss then the ability. A basic land type's own ability goes too, the type staying (CR
    // 305.6), and what is granted later is kept (CR 613.7). What made a permanent a land applied in layer 4, so one that loses that
    // ability is still affected (the ruling).
    statics: &[loses_all_abilities_and_has_a_delayed_one(all_lands, "All lands have \"{T}: Add one mana of any color\" and lose all other abilities.")],
    delayed: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color.")],
    ..oracle::TOXICRENE
};
