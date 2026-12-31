use cantrip_api::*;
use cantrip_mechanics::{effects, library, statics};
use cantrip_oracle as oracle;

/// "Other Pests, Bats, Insects, Snakes, and Spiders you control" (CR 613.4c, 205.3m): each once however many of the types it
/// has (the ruling), the types read through the words of Blex's text (CR 612.2), Blex itself left out.
fn other_pests_and_company(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let words = q.words(source);
    affected != source
        && q.controller(affected) == q.controller(source)
        && [Subtype::Pest, Subtype::Bat, Subtype::Insect, Subtype::Snake, Subtype::Spider].into_iter().any(|s| so_far.has_subtype(words.subtype(s)))
}

/// "Look at the top five cards of your library. You may put any number of them into your hand and the rest into your
/// graveyard. You lose 3 life for each card you put into your hand this way." (CR 701.20e, 119.3): life is no limit on the number
/// taken (the ruling); a card a replacement sent elsewhere was not put into the hand.
fn search_for_blex(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let taken = library::top_take_one_rest_to_graveyard(g, item.controller, item.object, 5, false, (0, u32::MAX), |_| true)?;
    g.lose_life(item.controller, 3 * taken.len() as i32);
    Ok(())
}

pub static BACK: CardDef = CardDef { spell: spell(&[], search_for_blex), ..oracle::SEARCH_FOR_BLEX };

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, other_pests_and_company, statics::plus_pt::<1, 1>, "Other Pests, Bats, Insects, Snakes, and Spiders you control get +1/+1.")],
    abilities: &[effects::dies_gain_life::<4>("When Blex dies, you gain 4 life.")],
    back: Some(&BACK),
    ..oracle::BLEX_VEXING_PEST
};
