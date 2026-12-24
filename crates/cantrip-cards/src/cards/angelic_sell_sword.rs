use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or another nontoken creature you control enters" (CR 603.6a): this creature entering, or another
/// creature under your control that is no token as it entered. The Mercenary is made whichever of the two entered.
fn this_or_another_nontoken_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_enters(q, me.source, event)
        .or_else(|| triggers::another_nontoken_you_control_enters::<{ triggers::CREATURE_TYPE }>(q, me, event))
}

/// "If its power is 6 or greater" (CR 603.4): this creature's power as the ability would trigger, and again as it resolves.
fn its_power_is_six_or_greater(q: &dyn Query, asker: &Asker) -> bool {
    q.chars(asker.source).power.unwrap_or(0) >= 6
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, this_or_another_nontoken_creature_you_control_enters),
            tokens::create_a_mercenary,
            "Whenever this creature or another nontoken creature you control enters, create a 1/1 red Mercenary creature token with \"{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery.\"",
        ),
        triggered(
            triggers::THIS_ATTACKS,
            |g, item| effects::draw(g, item, 1),
            "Whenever this creature attacks, if its power is 6 or greater, draw a card.",
        )
        .condition(its_power_is_six_or_greater),
    ],
    ..oracle::ANGELIC_SELL_SWORD
};

pub static EXTRA: &[&CardDef] = &[&tokens::MERCENARY];
