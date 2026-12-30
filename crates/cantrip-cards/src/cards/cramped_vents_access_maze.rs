use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers};
use cantrip_oracle as oracle;

pub static CRAMPED_VENTS: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_UNLOCK_THIS_LEFT_DOOR,
        effects::damage_target_and_gain_the_excess::<6>,
        "When you unlock this door, this Room deals 6 damage to target creature an opponent controls. You gain life equal to the excess damage dealt this way.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::CRAMPED_VENTS
};

/// "Once during each of your turns, you may cast a spell from your hand" for this alternative cost (CR 118.9): used up by a spell
/// cast for it this turn, which the history records as paid for by this ability.
fn once_each_of_your_turns(q: &dyn Query, asker: &Asker, spell: ObjectId, player: PlayerId) -> bool {
    player == asker.controller
        && q.state().turn.active == player
        && q.obj(spell).zone == Zone::hand(player)
        && !history::permission_used_this_turn(q, asker)
}

pub static ACCESS_MAZE: CardDef = CardDef {
    spell_alternatives: &[SpellAlternative {
        text: "Once during each of your turns, you may cast a spell from your hand by paying life equal to its mana value rather than paying its mana cost.",
        applies: once_each_of_your_turns,
        cost: InsteadOfManaCost::LifeForManaValue,
        flash: false,
        ..SpellAlternative::PLAIN
    }],
    ..oracle::ACCESS_MAZE
};

pub static CARD: CardDef = CardDef { split: Some((&CRAMPED_VENTS, &ACCESS_MAZE)), ..oracle::CRAMPED_VENTS_ACCESS_MAZE };

pub static EXTRA: &[&CardDef] = &[&CRAMPED_VENTS, &ACCESS_MAZE];
