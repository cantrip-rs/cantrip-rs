use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "All nonland permanents are legendary" (CR 205.4a, 613.1d, layer 4): every permanent on the battlefield that is not a land, as the
/// earlier layers left it, gains the legendary supertype. Lands keep their supertypes.
fn nonland_permanent(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, so_far: &Chars) -> bool {
    !so_far.is(CardType::Land)
}

fn becomes_legendary(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.supertypes.legendary = true;
}

pub static CARD: CardDef = CardDef {
    opening_hand: Some(statics::BEGIN_ON_THE_BATTLEFIELD),
    statics: &[static_ability(Layer::Type, nonland_permanent, becomes_legendary, "All nonland permanents are legendary.")],
    ..oracle::LEYLINE_OF_SINGULARITY
};
