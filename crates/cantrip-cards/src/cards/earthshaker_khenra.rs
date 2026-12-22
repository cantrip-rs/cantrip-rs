use cantrip_api::*;
use cantrip_mechanics::{effects, eternalize, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature with power less than or equal to this creature's power" (CR 115.1, 208.1): both powers are read as the target is
/// chosen and again as the ability resolves (CR 608.2b), so an eternalized token judges by its own power of 4. If this creature has
/// left by then, its power is the one it last had on the battlefield (CR 608.2h).
fn power_at_most_its_source_power(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    targets::creature_filter(q, asker, t)
        && matches!((q.chars(id).power, q.chars(asker.source).power), (Some(p), Some(limit)) if p <= limit)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::first_target_cant_block_this_turn,
            "When this creature enters, target creature with power less than or equal to this creature's power can't block this turn.",
        )
        .targets(&[target(power_at_most_its_source_power)]),
        eternalize::ability(
            mana("{4}{R}{R}"),
            "Eternalize {4}{R}{R} ({4}{R}{R}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a 4/4 black Zombie Jackal Warrior with no mana cost. Eternalize only as a sorcery.)",
        ),
    ],
    ..oracle::EARTHSHAKER_KHENRA
};
