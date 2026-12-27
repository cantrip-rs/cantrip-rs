use cantrip_api::*;
use cantrip_mechanics::cleave;
use cantrip_oracle as oracle;

/// "Draw three cards. [Your maximum hand size is reduced by three for the rest of the game.]" (CR 402.2): cast for its cleave cost, the
/// second sentence is gone (CR 702.148a). The reduction is an effect on the player that nothing ends.
fn draw_three_and_reduce_your_maximum_hand_size(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let reduced = !cleave::cleaved(g, item.object);
    g.draw(item.controller, 3);
    if reduced {
        g.end_sentence();
        g.add_player_effect(item.controller, item.object, EffectKind::MaximumHandSizeReduced(3), Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_three_and_reduce_your_maximum_hand_size),
    ways: &[cleave::way(mana("{3}{U}{U}"), "Cleave {3}{U}{U}")],
    ..oracle::INSPIRED_IDEA
};
