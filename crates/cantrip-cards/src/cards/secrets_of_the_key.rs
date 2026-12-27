use cantrip_api::*;
use cantrip_mechanics::{flashback, tokens, zone_cast_from};
use cantrip_oracle as oracle;

/// "Investigate. If this spell was cast from a graveyard, investigate twice instead." (CR 701.16a): one Clue, or two when the
/// spell was cast from a graveyard, as its flashback is.
fn investigate_or_twice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if zone_cast_from(g, item.object) == Some(ZoneKind::Graveyard) {
        tokens::investigate_twice(g, item)
    } else {
        tokens::investigate(g, item.controller)
    }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], investigate_or_twice),
    ways: &[flashback::way(cost("{3}{U}"), "Flashback {3}{U}")],
    ..oracle::SECRETS_OF_THE_KEY
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
