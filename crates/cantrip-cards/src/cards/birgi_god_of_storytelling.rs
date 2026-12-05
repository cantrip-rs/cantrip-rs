use cantrip_api::*;
use cantrip_mechanics::triggers::YOU_CAST_A_SPELL;
use cantrip_mechanics::{library, your_turn};
use cantrip_oracle as oracle;

/// "Whenever you cast a spell, add {R}. Until end of turn, you don't lose this mana as steps and phases end" (CR 106.4,
/// 514.2): a triggered ability that uses the stack, not a mana ability (the ruling; CR 605.1b), whose red mana stays in the
/// pool past the steps and phases before the turn's end.
fn add_r_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana_until_end_of_turn(item.controller, Mana::R, 1);
    Ok(())
}

/// "Creatures you control ... during each of your turns" (CR 702.142b, 602.5b): the boasting creature is a creature Birgi's
/// controller controls, and the turn is theirs.
fn your_creatures_on_your_turn(q: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    your_turn(q, asker) && q.controller(creature) == asker.controller && q.chars(creature).is(CardType::Creature)
}

/// "Discard a card: Exile the top two cards of your library. You may play those cards this turn." (CR 406, 305.1, 514.2):
/// see `library::exile_top_play_this_turn`. The discarded card is not one of "those cards" (the ruling).
fn exile_top_two_play_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::exile_top_play_this_turn(g, item.controller, 2);
    Ok(())
}

/// Harnfel, Horn of Bounty, the modal double-faced card's back face (CR 712.3b).
pub static BACK: CardDef = CardDef {
    abilities: &[ability(
        discard_cards(1),
        exile_top_two_play_this_turn,
        "Discard a card: Exile the top two cards of your library. You may play those cards this turn.",
    )],
    ..oracle::HARNFEL_HORN_OF_BOUNTY
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOU_CAST_A_SPELL,
        add_r_until_end_of_turn,
        "Whenever you cast a spell, add {R}. Until end of turn, you don't lose this mana as steps and phases end.",
    )],
    // "Creatures you control can boast twice during each of your turns rather than once" (CR 702.142b, 602.5b).
    activation_allowances: &[ActivationAllowance {
        abilities: LimitedAbilities::Boast,
        times: ActivationTimes::RatherThanOnce(2),
        applies: your_creatures_on_your_turn,
    }],
    back: Some(&BACK),
    ..oracle::BIRGI_GOD_OF_STORYTELLING
};
