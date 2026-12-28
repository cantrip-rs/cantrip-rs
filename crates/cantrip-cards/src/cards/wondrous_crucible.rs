use cantrip_api::*;
use cantrip_mechanics::{copy, library, statics, triggers};
use cantrip_oracle as oracle;

/// "Permanents you control" (CR 613.1f, layer 6), by control and not ownership, the Crucible included.
fn permanents_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    q.controller(affected) == q.controller(source)
}

/// "Mill two cards, then exile a nonland card at random from your graveyard. Copy it. You may cast the copy without paying its mana
/// cost." (CR 701.17a, 701.9b, 707.12, 608.2g): the card is chosen as this resolves from the whole graveyard after the mill; the
/// copy of it, wherever it went (CR 400.7j), is cast as this resolves or ceases to exist, the card staying exiled (the rulings).
fn mill_exile_and_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.mill(you, 2);
    g.end_sentence();
    let nonland: Vec<ObjectId> = g.state().graveyard_cards(you).filter(|&card| !g.chars(card).is(CardType::Land)).collect();
    let Some(card) = library::random_of(g, &nonland) else { return Ok(()) };
    for exiled in g.exile_all(&[card]) {
        g.end_sentence();
        copy::may_cast_a_copy_without_paying(g, you, exiled)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    delayed: &[triggers::ward::<2>("Ward {2} (Whenever this permanent becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)")],
    statics: &[static_ability(Layer::Ability, permanents_you_control, statics::grant_delayed_ability, "Permanents you control have ward {2}.")],
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        mill_exile_and_copy,
        "At the beginning of your end step, mill two cards, then exile a nonland card at random from your graveyard. Copy it. You may cast the copy without paying its mana cost.",
    )],
    ..oracle::WONDROUS_CRUCIBLE
};
