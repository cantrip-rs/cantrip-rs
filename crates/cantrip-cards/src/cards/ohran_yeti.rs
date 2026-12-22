use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target snow creature" (CR 115.1, 205.4g), whoever controls it.
fn snow_creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.chars(id).is(CardType::Creature) && q.chars(id).supertypes.snow)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{S}"), effects::first_target_gains_first_strike, "{2}{S}: Target snow creature gains first strike until end of turn.")
        .targets(&[target(snow_creature)])],
    ..oracle::OHRAN_YETI
};
