use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or another nontoken creature you control enters" (CR 603.6a): itself, a token copy of it too, or another
/// creature that is no token.
fn this_or_another_nontoken_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_enters(q, me.source, event).or_else(|| triggers::nontoken_you_control_enters::<{ triggers::CREATURE_TYPE }>(q, me, event))
}

fn venture_and_gain_three_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::venture_into_the_dungeon(g, item)?;
    effects::gain_three_life(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, this_or_another_nontoken_creature_you_control_enters),
            effects::venture_into_the_dungeon,
            "Whenever this creature or another nontoken creature you control enters, venture into the dungeon.",
        ),
        ability(cost("{W}").and(DISCARD_THIS), venture_and_gain_three_life, "{W}, Discard this card: Venture into the dungeon and you gain 3 life.").from(ZoneKind::Hand),
    ],
    ..oracle::RADIANT_SOLAR
};
