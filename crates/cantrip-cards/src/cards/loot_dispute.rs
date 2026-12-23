use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

use super::undercity::CARD as UNDERCITY;

/// "You take the initiative and create a Treasure token" (CR 727.1, 111.10a).
fn take_the_initiative_and_create_a_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.take_initiative(item.controller);
    tokens::create_a_treasure(g, item)
}

/// "Whenever you attack the player who has the initiative" (CR 508.1m, 727.1): once a declaration, however many creatures attack
/// that player, and not for an attack on a planeswalker they control.
fn you_attack_the_player_who_has_the_initiative(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::you_attack_a_player(q, me, event).filter(|fired| fired.subject.player().is_some_and(|p| q.state().player(p).initiative))
}

/// "Whenever you complete a dungeon" (CR 701.49, 309.7).
fn you_complete_a_dungeon(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::DungeonCompleted { player, .. } if *player == me.controller => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            take_the_initiative_and_create_a_treasure,
            "When this enchantment enters, you take the initiative and create a Treasure token.",
        ),
        triggered(
            when_asked(EventMask::ATTACKS, you_attack_the_player_who_has_the_initiative),
            tokens::create_a_treasure,
            "Whenever you attack the player who has the initiative, create a Treasure token.",
        ),
        triggered(
            when_asked(EventMask::DUNGEON_COMPLETED, you_complete_a_dungeon),
            tokens::create_a_dragon_5_5,
            "Loud Ruckus — Whenever you complete a dungeon, create a 5/5 red Dragon creature token with flying.",
        ),
    ],
    ..oracle::LOOT_DISPUTE
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE, &tokens::DRAGON_5_5, &UNDERCITY];
