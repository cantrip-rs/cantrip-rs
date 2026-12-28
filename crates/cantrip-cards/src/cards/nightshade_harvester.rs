use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a land an opponent controls enters" (CR 603.6a): about the player who controls it as it entered, the one who
/// loses the life.
fn an_opponents_land_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    Fired::about(Target::Player(q.controller(triggers::opponents_land_entering(q, me, event)?)))
}

/// "That player loses 1 life. Put a +1/+1 counter on this creature.": two sentences, and the counter whether or not any
/// life was lost.
fn loses_one_life_then_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::that_player_loses_life::<1>(g, item)?;
    g.end_sentence();
    effects::plus_one_counter_on_this(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, an_opponents_land_enters),
        loses_one_life_then_counter,
        "Whenever a land an opponent controls enters, that player loses 1 life. Put a +1/+1 counter on this creature.",
    )],
    ..oracle::NIGHTSHADE_HARVESTER
};
