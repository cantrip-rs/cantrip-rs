use cantrip_api::select::part;
use cantrip_api::*;
use cantrip_mechanics::select::{up_to, Part, Selection};
use cantrip_mechanics::{lands, library, mana};
use cantrip_oracle as oracle;

fn artifact_with_a_mana_ability_or_basic_land(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| lands::is_basic_land_card(q, card) || (q.chars(card).is(CardType::Artifact) && mana::has_a_mana_ability(q.card_table(), &q.chars(card))))
}

/// "An artifact card with a mana ability or a basic land card" (CR 205.2a, 205.4): the two kinds together, a basic land card
/// being a land with the basic supertype (CR 205.4a). One such card, or none: a search for a quality may find nothing (CR 701.23b).
const ARTIFACT_WITH_A_MANA_ABILITY_OR_BASIC_LAND: Part = part(&(artifact_with_a_mana_ability_or_basic_land as SelectFn), 0, "");
const ONE_SUCH_CARD: Selection = Selection::of(up_to(1), &[ARTIFACT_WITH_A_MANA_ABILITY_OR_BASIC_LAND])
    .called("artifact card with a mana ability or basic land card");

/// "Search your library for an artifact card with a mana ability or a basic land card, reveal it, put it into your hand, then
/// shuffle" (CR 701.23, 701.20, 701.24): the card is revealed (CR 701.20), and the library is shuffled whether or not one is found.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, ONE_SUCH_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}").and(TAP).and(SACRIFICE_THIS), search, "{1}, {T}, Sacrifice this artifact: Search your library for an artifact card with a mana ability or a basic land card, reveal it, put it into your hand, then shuffle.")],
    ..oracle::MOONSILVER_KEY
};
