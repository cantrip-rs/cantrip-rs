use cantrip_api::*;
use cantrip_mechanics::{choose_color, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "You gain protection from the color of your choice until end of turn" (CR 702.16a): the color is chosen as it resolves (CR
/// 608.2d), and "you" keeps the protection whatever becomes of the Tiger.
fn protection_from_a_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = choose_color(g, item.controller, item.object)?;
    g.add_player_effect(item.controller, item.object, EffectKind::PlayerProtection(ColorSet::of(color)), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        protection_from_a_color,
        "When this creature enters, you gain protection from the color of your choice until end of turn. (You can't be targeted, dealt damage, or enchanted by anything of the chosen color.)",
    )],
    ..oracle::SEHTS_TIGER
};
