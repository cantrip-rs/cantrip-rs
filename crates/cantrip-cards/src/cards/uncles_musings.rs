use cantrip_api::*;
use cantrip_mechanics::{choose, select, sunburst};
use cantrip_oracle as oracle;

/// Converge: "Return up to X permanent cards from your graveyard to your hand, where X is the number of colors of mana spent to
/// cast this spell" (CR 207.2c, 400.3, 608.2d): not targeted, so the cards are chosen as the spell resolves, from the permanent
/// cards in your graveyard. A copy was not cast, so X is zero and nothing is chosen (`sunburst::colors_spent`).
///
/// "Exile Uncle's Musings.": its last instruction (CR 608.2c), so it goes to exile rather than to its owner's graveyard.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let x = sunburst::colors_spent(g, item.object) as u32;
    if x > 0 {
        let mut graveyard: Vec<ObjectId> = g.state().graveyard_cards(player).collect();
        graveyard.reverse();
        let rule = select::Selection::of(select::up_to(x), &[select::PERMANENT_CARD]);
        let taken = choose::select(g, player, item.object, Purpose::PutIntoHand, graveyard, rule)?;
        g.return_to_hand(&taken);
    }
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::UNCLES_MUSINGS };
