use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Draw cards equal to the greatest mana value among historic permanents you control." (CR 700.6, 202.3, 608.2h): artifacts,
/// legendary permanents and Sagas are historic; an {X} in a permanent's cost counts as 0 (CR 202.3e), and with none it is 0.
fn draw_the_greatest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let greatest = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| triggers::is_historic_chars(&g.chars(id)))
        .map(|id| g.mana_value(id))
        .max()
        .unwrap_or(0);
    effects::draw(g, item, greatest)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_the_greatest), ..oracle::TRAVERSE_ETERNITY };
