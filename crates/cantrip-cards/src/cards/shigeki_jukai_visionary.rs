use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, targets};
use cantrip_oracle as oracle;

/// "Reveal the top four cards of your library. You may put a land card from among them onto the battlefield tapped. Put the
/// rest into your graveyard." (CR 701.20, 400.3): the land is chosen as the ability resolves, though Shigeki has left as its
/// cost (CR 608.2h).
fn reveal_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::reveal_top_select_onto_battlefield_rest_to_graveyard(g, item.controller, item.object, 4, select::land_cards(select::up_to(1)), true)?;
    Ok(())
}

/// "Target nonlegendary card from your graveyard" (CR 115.1, 205.4a): a card there that isn't legendary.
fn nonlegendary_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::any_card_in_your_graveyard(q, asker, t) && matches!(t, Target::Object(id) if !q.chars(id).supertypes.legendary)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{G}").and(TAP).and(RETURN_THIS), reveal_four, "{1}{G}, {T}, Return Shigeki to its owner's hand: Reveal the top four cards of your library. You may put a land card from among them onto the battlefield tapped. Put the rest into your graveyard."),
        // Channel (CR 207.2c): X is announced, both {X} paid (CR 107.3i), and the X targets are chosen after it (CR 601.2b-c).
        ability(cost("{X}{X}{G}{G}").and(DISCARD_THIS), effects::return_each_target_to_hand, "Channel \u{2014} {X}{X}{G}{G}, Discard this card: Return X target nonlegendary cards from your graveyard to your hand.")
            .targets(&[target(nonlegendary_card_in_your_graveyard).counted()])
            .targets_after_x()
            .from(ZoneKind::Hand),
    ],
    ..oracle::SHIGEKI_JUKAI_VISIONARY
};
