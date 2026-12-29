use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell." with the alternative cost "You may sacrifice a nontoken blue creature rather than pay this
/// spell's mana cost." (CR 118.9).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effects::counter_first_target),
    ways: &[way(Cost::sacrifice(1, targets::filters::nontoken_creature_of_color::<{ cost_reduction::color(Color::Blue) }>), ZoneKind::Hand, "Sacrifice a nontoken blue creature")],
    ..oracle::FLARE_OF_DENIAL
};
