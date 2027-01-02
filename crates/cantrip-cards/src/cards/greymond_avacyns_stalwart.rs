use cantrip_api::*;
use cantrip_mechanics::{choose, lands, statics};
use cantrip_oracle as oracle;

const ABILITIES: &str = "Humans you control have each of the chosen abilities.";
const BIGGER: &str = "As long as you control four or more Humans, Humans you control get +2/+2.";

/// "As Greymond enters, choose two abilities from among first strike, vigilance, and lifelink." (CR 614.12a): which two of three,
/// kept on the permanent (CR 607.2d); a copy entering makes its own.
fn choose_two_abilities(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::option_as_enters(g, entering, &CARD, 0..3)
}

/// "Each of the chosen abilities" (CR 613.1f), by the pair chosen, in the order of the card's `labels`.
fn have_the_chosen_abilities(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    match q.state().chosen_option(q.linked_to(source)).map(|c| c.index) {
        Some(0) => {
            statics::have_first_strike(q, source, chars);
            statics::have_vigilance(q, source, chars);
        }
        Some(1) => {
            statics::have_first_strike(q, source, chars);
            statics::have_lifelink(q, source, chars);
        }
        Some(2) => statics::have_vigilance_and_lifelink(q, source, chars),
        _ => {}
    }
}

/// "As long as you control four or more Humans, Humans you control" (CR 613.4c): every Human permanent counts, the type read
/// through the words of the text (CR 612.2).
fn humans_while_you_control_four(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    if !statics::your_of_subtype::<{ lands::sub(Subtype::Human) }>(q, source, affected, so_far) {
        return false;
    }
    let human = q.words(source).subtype(Subtype::Human);
    let you = q.controller(source);
    q.state().battlefield().iter().filter(|&&id| q.controller(id) == you && q.chars(id).has_subtype(human)).count() >= 4
}

pub static CARD: CardDef = CardDef {
    enters: Some(choose_two_abilities),
    labels: &["First strike and vigilance", "First strike and lifelink", "Vigilance and lifelink"],
    statics: &[
        static_ability(Layer::Ability, statics::your_of_subtype::<{ lands::sub(Subtype::Human) }>, have_the_chosen_abilities, ABILITIES),
        static_ability(Layer::PtModify, humans_while_you_control_four, statics::plus_pt::<2, 2>, BIGGER),
    ],
    ..oracle::GREYMOND_AVACYNS_STALWART
};
