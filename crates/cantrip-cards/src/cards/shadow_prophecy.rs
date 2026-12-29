use cantrip_api::*;
use cantrip_mechanics::{domain, effects, library};
use cantrip_oracle as oracle;

/// "Domain \u{2014} Look at the top X cards of your library, where X is the number of basic land types among lands you control. Put up to
/// two of them into your hand and the rest into your graveyard. You lose 2 life." X is counted as the spell resolves (CR 608.2h).
fn look_at_top_domain_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = usize::from(domain::count(g, item.controller));
    library::top_take_one_rest_to_graveyard(g, item.controller, item.object, x, false, (0, 2), |_| true)?;
    g.end_sentence();
    effects::you_lose_life::<2>(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], look_at_top_domain_cards), ..oracle::SHADOW_PROPHECY };
