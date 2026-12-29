use cantrip_api::*;
use cantrip_mechanics::vivid;
use cantrip_oracle as oracle;

/// "Draw a card for each color among permanents you control." (CR 105.2): each color once however many permanents have it,
/// colorless none, counted as the ability resolves. The cost is the same on the battlefield and from the graveyard.
fn draw_for_colors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let colors = vivid::count(g, item.controller);
    g.draw(item.controller, colors as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{5}{U}{U}"), draw_for_colors, "{5}{U}{U}: Draw a card for each color among permanents you control."),
        ability(
            cost("{5}{U}{U}").and(EXILE_THIS),
            draw_for_colors,
            "{5}{U}{U}, Exile this card from your graveyard: Draw a card for each color among permanents you control.",
        )
        .from(ZoneKind::Graveyard),
    ],
    ..oracle::SOUL_OF_RAVNICA
};
