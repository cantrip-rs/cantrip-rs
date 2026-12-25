use cantrip_api::*;
use cantrip_mechanics::select::{self, as_many_as_can, Selection};
use cantrip_mechanics::{choose, statics};
use cantrip_oracle as oracle;

/// "The name of a nonland card revealed this way": one card among all the hands, so one name, not one for each opponent.
const A_NONLAND_CARD: Selection = Selection::of(as_many_as_can(1), &[select::NONLAND]).called("nonland");

/// "As Alhammarret enters, each opponent reveals their hand. You choose the name of a nonland card revealed this way." (CR 614.12a,
/// 701.20a, 201.4): the hands are revealed before it is on the battlefield. The controller chooses a nonland card among them, and
/// its name is the chosen one; of a split card they choose the name of one half (CR 201.4b). With no nonland card revealed no name
/// is chosen, and nothing is barred.
fn name_a_revealed_nonland_card(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let (you, source) = (entering.controller, entering.object);
    let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
    let mut revealed = Vec::new();
    for opponent in opponents {
        let hand = g.hand_of(opponent).to_vec();
        if !hand.is_empty() {
            g.reveal(opponent, &hand);
            revealed.extend(hand);
        }
    }
    let Some(&chosen) = choose::select(g, you, source, Purpose::ChooseAsEnters, revealed, A_NONLAND_CARD)?.first() else { return Ok(()) };
    let card = g.chars(chosen).card;
    entering.chosen_card = Some(match g.card(card).split {
        Some((left, right)) => {
            let halves = [g.card_id(left), g.card_id(right)];
            halves[usize::from(choose::one_of(g, you, source, halves.map(Label::Name).to_vec())?)]
        }
        None => card,
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(name_a_revealed_nonland_card),
    // "Your opponents can't cast spells with the chosen name (as long as this creature is on the battlefield)." (CR 101.2, 601.3)
    spell_rules: &[statics::opponents_cant_cast_the_chosen_name],
    ..oracle::ALHAMMARRET_HIGH_ARBITER
};
