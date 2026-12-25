use cantrip_api::*;
use cantrip_mechanics::{choose, effects, exile_and_return_transformed, pump, select, statics, targets, triggers};
use cantrip_oracle as oracle;

/// II: "Return up to one other target nonland permanent to its owner's hand. Then each opponent discards a card" (CR 608.2c, 701.9b):
/// with no target chosen the opponents discard all the same.
fn chapter_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    g.end_sentence();
    effects::each_opponent_discards_a_card(g, item)
}

/// III: "Exile this Saga, then return it to the battlefield transformed under your control": the ability's controller's, who
/// need not own it (CR 712.11a). A Saga that is not a double-faced card, a copy of one, stays in exile (the ruling).
fn chapter_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_and_return_transformed(g, item.object, item.controller)
}

// --- O-Kagachi Made Manifest -----------------------------------------------------------------------------------------

/// "Defending player chooses a nonland card in your graveyard. Return that card to your hand. This creature gets +X/+0 until end of
/// turn, where X is the mana value of that card" (CR 508.5, 608.2c, 202.3): the player this creature attacks, or whose planeswalker or
/// battle it attacks. With no nonland card there nothing is chosen, and nothing follows.
fn defending_player_returns_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(defender) = g.defending_player(item.object) else { return Ok(()) };
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(item.controller).filter(|&card| !g.chars(card).is(CardType::Land)).collect();
    let rule = select::Selection::of(select::exactly(1), &[select::NONLAND]).called("nonland");
    let Some(&card) = choose::select(g, defender, item.object, Purpose::ReturnToHand, graveyard, rule)?.first() else { return Ok(()) };
    let mana_value = g.mana_value(card) as i32;
    g.end_sentence();
    g.return_to_hand(&[card]);
    g.end_sentence();
    pump(g, item.object, item.object, mana_value, 0);
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        defending_player_returns_a_card,
        "Whenever this creature attacks, defending player chooses a nonland card in your graveyard. Return that card to your hand. This creature gets +X/+0 until end of turn, where X is the mana value of that card.",
    )],
    statics: &[characteristic_defining(Layer::Color, statics::all_colors, "O-Kagachi Made Manifest is all colors.")],
    ..oracle::O_KAGACHI_MADE_MANIFEST
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::exile_first_target, "I \u{2014} Exile target nonland permanent an opponent controls.").targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS]),
        chapter(2, chapter_two, "II \u{2014} Return up to one other target nonland permanent to its owner's hand. Then each opponent discards a card.")
            .targets(&[up_to_one(targets::other_nonland_permanent_filter)]),
        chapter(3, chapter_three, "III \u{2014} Exile this Saga, then return it to the battlefield transformed under your control."),
    ],
    back: Some(&BACK),
    ..oracle::THE_KAMI_WAR
};
