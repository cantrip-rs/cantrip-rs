use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "If no spells were cast last turn" (CR 603.4): asked as the ability triggers and again as it resolves.
fn no_spells_last_turn(q: &dyn Query, _: &Asker) -> bool {
    history::casts_last_turn(q).next().is_none()
}

/// "If a player cast two or more spells last turn" (CR 603.4): one player cast at least two; two players casting one each do
/// not count (the rulings).
fn a_player_cast_two_last_turn(q: &dyn Query, _: &Asker) -> bool {
    q.state().seats().any(|p| history::casts_last_turn(q).filter(|c| c.player == p).nth(1).is_some())
}

/// "Transform this creature." (CR 701.27): nothing if it has transformed since the ability was put on the stack (CR 701.27g).
fn transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.transform_by(item.object, item)
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::BLOCKS, triggers::blocks_or_becomes_blocked),
            effects::damage_that_creature::<2>,
            "Whenever this creature blocks or becomes blocked by a creature, this creature deals 2 damage to that creature.",
        ),
        triggered(triggers::EACH_UPKEEP, transform, "At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.")
            .condition(a_player_cast_two_last_turn),
    ],
    ..oracle::FLAMEHEART_WEREWOLF
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::BLOCKS, triggers::blocks_or_becomes_blocked),
            effects::damage_that_creature::<1>,
            "Whenever this creature blocks or becomes blocked by a creature, this creature deals 1 damage to that creature.",
        ),
        triggered(triggers::EACH_UPKEEP, transform, "At the beginning of each upkeep, if no spells were cast last turn, transform this creature.")
            .condition(no_spells_last_turn),
    ],
    back: Some(&BACK),
    ..oracle::KESSIG_FORGEMASTER
};
