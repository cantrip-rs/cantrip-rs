use cantrip_api::*;
use cantrip_mechanics::{library, prevention, select};
use cantrip_oracle as oracle;

/// "Search your library for up to X basic land cards, where X is the number of creatures attacking you, put those cards onto
/// the battlefield tapped, then shuffle. Prevent all combat damage that would be dealt this turn." (CR 508.1b, 608.2h, 701.23,
/// 615.1): attacking you, not a planeswalker or battle; counted as the spell resolves. With none attacking, X is 0, and the
/// library is still searched and shuffled.
fn respite(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = Target::Player(item.controller);
    let x = g.state().attackers.iter().filter(|a| a.target == you).count() as u32;
    library::find_to_battlefield(g, item.controller, item.object, select::basic_land_cards(select::up_to(x)), true)?;
    g.end_sentence();
    prevention::all_combat_damage_listed_first_this_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], respite),
    granted_preventions: &[prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn.")],
    ..oracle::JAHEIRAS_RESPITE
};
