use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "All lands": every land on the battlefield, whoever controls it, as layers 1 to 5 made it (CR 613.1f).
fn all_lands(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Land)
}

pub static CARD: CardDef = CardDef {
    // "All lands have indestructible." (CR 702.12a, 613.1f)
    statics: &[static_ability(Layer::Ability, all_lands, statics::have_indestructible, "All lands have indestructible.")],
    ..oracle::TERRA_ETERNAL
};
