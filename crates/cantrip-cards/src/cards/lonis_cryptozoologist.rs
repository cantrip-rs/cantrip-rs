use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{choose, library, targets, tokens, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Investigate" (CR 701.16a): one Clue for its controller.
fn investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::investigate(g, item.controller)
}

/// A Clue (CR 205.3g), an artifact type that no text change reaches.
fn clue(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(Subtype::Clue)
}

/// "Target opponent reveals the top X cards of their library. You may put a nonland permanent card with mana value X or less from among
/// them onto the battlefield under your control. That player puts the rest on the bottom of their library in a random order." (CR
/// 107.3a, 701.20a, 401.4): X is the number of Clues sacrificed. Lonis's controller chooses, and a card not taken goes to the bottom of
/// its owner's library.
fn reveal_x_and_take_a_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let x = item.x as u32;
    let revealed = top_of_library(g, opponent, x as usize);
    if revealed.is_empty() {
        return Ok(());
    }
    g.reveal(opponent, &revealed);
    let rule = Selection::new(select::up_to(1))
        .with(select::PERMANENT_CARD)
        .with(select::NONLAND)
        .with(select::mana_value_at_most(x))
        .called("nonland permanent card with mana value X or less");
    for card in choose::select(g, item.controller, item.object, Purpose::PutOntoBattlefield, revealed.clone(), rule)? {
        g.put_onto_battlefield(card, item.controller, false)?;
    }
    g.end_sentence();
    library::rest_to_bottom_in_random_order(g, opponent, &revealed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_nontoken_you_control_enters::<{ CardType::Creature as u8 }>),
            investigate,
            "Whenever another nontoken creature you control enters, investigate.",
        ),
        ability(
            TAP.and(measured(&pay::chosen::SACRIFICE, clue)),
            reveal_x_and_take_a_permanent,
            "{T}, Sacrifice X Clues: Target opponent reveals the top X cards of their library. You may put a nonland permanent card with mana value X or less from among them onto the battlefield under your control. That player puts the rest on the bottom of their library in a random order.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::LONIS_CRYPTOZOOLOGIST
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
