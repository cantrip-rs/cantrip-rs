use cantrip_api::*;
use cantrip_mechanics::{choose_color, effects};
use cantrip_oracle as oracle;

/// "This creature gets +1/+1 and becomes the color of your choice until end of turn" (CR 105.3, 611.2a, 613.1e, 613.4c): the color
/// is chosen first, then one instruction of two continuous effects from the ability's source, both of which do nothing once it has
/// left the battlefield (CR 400.7). Its colors are the chosen one alone.
fn gets_plus_one_and_becomes_chosen_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = choose_color(g, item.controller, item.object)?;
    g.one_instruction(&mut |g| {
        effects::this_gets::<1, 1>(g, item)?;
        g.add_effect(item.object, item.object, EffectKind::SetColors(ColorSet::of(color)), Duration::EndOfTurn);
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard_cards(1),
        gets_plus_one_and_becomes_chosen_color,
        "Discard a card: This creature gets +1/+1 and becomes the color of your choice until end of turn.",
    )],
    ..oracle::WILD_MONGREL
};
