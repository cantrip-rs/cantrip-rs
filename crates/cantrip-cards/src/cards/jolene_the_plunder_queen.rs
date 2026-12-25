use cantrip_api::*;
use cantrip_mechanics::replacements::{plus_a_treasure, treasure_tokens_under_your_control};
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Whenever a player attacks one or more of your opponents" (CR 508.1m): one declaration of attackers by a player in which at
/// least one creature attacks a player who is an opponent of this ability's controller. Each declaration is its own, and the
/// ability is about the attacking player, so the attacking player is the one who creates the Treasure. The controller's own
/// attacks count too: the controller is a player. A creature attacking a planeswalker is not attacking a player (CR 508.1b).
fn a_player_attacks_one_or_more_of_your_opponents(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { player, .. }
            if q.state().attackers.iter().any(|a| {
                q.controller(a.id) == *player && matches!(a.target, Target::Player(o) if q.state().opponents(me.controller).any(|x| x == o))
            }) =>
        {
            Fired::about(Target::Player(*player))
        }
        _ => None,
    }
}

/// "that attacking player creates a Treasure token" (CR 111.2): the player the ability is about creates the Treasure.
fn that_attacking_player_creates_a_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(p) = item.subject {
        tokens::create_treasure(g, p)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKERS_DECLARED, a_player_attacks_one_or_more_of_your_opponents),
            that_attacking_player_creates_a_treasure,
            "Whenever a player attacks one or more of your opponents, that attacking player creates a Treasure token.",
        ),
        ability(
            sacrifice(5, targets::filters::treasure),
            effects::counters_on_self::<{ CounterKind::PlusOne as usize }, 5>,
            "Sacrifice five Treasures: Put five +1/+1 counters on Jolene.",
        ),
    ],
    replacements: &[plus_tokens(
        treasure_tokens_under_your_control,
        plus_a_treasure,
        "creates those tokens plus an additional Treasure token instead",
    )],
    ..oracle::JOLENE_THE_PLUNDER_QUEEN
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
