use cantrip_api::*;
use cantrip_mechanics::{manifest, triggers};
use cantrip_oracle as oracle;

/// "You manifest the top card of that player's library" (CR 701.40a, 110.2a): under this ability's controller's control, the
/// player whose upkeep began being the trigger's subject.
fn you_manifest_the_top_card_of_that_players_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(player) = item.subject {
        manifest::manifest_top_of(g, item.controller, player)?;
    }
    Ok(())
}

/// "Whenever a creature you control but don't own dies" (CR 700.4, 108.3, 603.10a): its controller as it last was; the trigger is
/// about it.
fn creature_you_control_but_dont_own_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } if q.obj(*old).owner != me.controller => {
            triggers::creature_you_control_dies(q, me, event)?;
            Fired::about(Target::Object(*old))
        }
        _ => None,
    }
}

/// "Its owner loses 2 life and you gain 2 life" (CR 119.3).
fn its_owner_loses_two_and_you_gain_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(died) = item.subject {
        let owner = g.obj(died).owner;
        g.lose_life(owner, 2);
        g.gain_life(item.controller, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EACH_OPPONENTS_UPKEEP,
            you_manifest_the_top_card_of_that_players_library,
            "At the beginning of each opponent's upkeep, you manifest the top card of that player's library.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, creature_you_control_but_dont_own_dies),
            its_owner_loses_two_and_you_gain_two,
            "Whenever a creature you control but don't own dies, its owner loses 2 life and you gain 2 life.",
        ),
    ],
    ..oracle::THIEVING_AMALGAM
};
