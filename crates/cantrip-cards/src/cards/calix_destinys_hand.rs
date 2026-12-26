use cantrip_api::*;
use cantrip_mechanics::{library::{self, Rest}, targets};
use cantrip_oracle as oracle;

/// "Look at the top four cards of your library. You may reveal an enchantment card from among them and put that card into your hand.
/// Put the rest on the bottom of your library in a random order." (CR 701.20a, 401.4).
fn look_for_an_enchantment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let wanted = |c: &Chars| c.is(CardType::Enchantment);
    library::look_at_top(g, item.controller, item.object, 4, (0, 1), true, wanted, Rest::BottomRandom).map(drop)
}

/// "Target creature or enchantment you don't control" (CR 115.1).
fn creature_or_enchantment_you_dont_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_or_enchantment(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) != asker.controller)
}

/// "Target enchantment you control" (CR 115.1).
fn enchantment_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id)
        if q.is_on_battlefield(id) && q.controller(id) == asker.controller && q.chars(id).is(CardType::Enchantment))
}

/// "Exile target creature or enchantment you don't control until target enchantment you control leaves the battlefield." (CR 610.3):
/// tied to the enchantment, not to Calix. With the enchantment gone or no longer a legal target nothing is exiled (CR 610.3a, the
/// ruling).
fn bind_to_an_enchantment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(exiled), Some(enchantment)) = (targets::object(g, item, 0), targets::object(g, item, 1)) else { return Ok(()) };
    let until = Linked { object: enchantment, ..g.linked(item) };
    g.exile_with(&[exiled], until, true);
    Ok(())
}

/// "Return all enchantment cards from your graveyard to the battlefield." (CR 303.4f, 303.4g): at once, an Aura attached to what its
/// controller chooses among what is already there, or left where it is.
fn return_all_enchantments(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards: Vec<(ObjectId, PlayerId)> =
        g.state().graveyard_cards(you).filter(|&card| g.chars(card).is(CardType::Enchantment)).map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&cards)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            look_for_an_enchantment,
            "+1: Look at the top four cards of your library. You may reveal an enchantment card from among them and put that card into your hand. Put the rest on the bottom of your library in a random order.",
        ),
        ability(
            loyalty(-3),
            bind_to_an_enchantment,
            "\u{2212}3: Exile target creature or enchantment you don't control until target enchantment you control leaves the battlefield.",
        )
        .targets(&[target(creature_or_enchantment_you_dont_control), target(enchantment_you_control)]),
        ability(loyalty(-7), return_all_enchantments, "\u{2212}7: Return all enchantment cards from your graveyard to the battlefield."),
    ],
    ..oracle::CALIX_DESTINYS_HAND
};
