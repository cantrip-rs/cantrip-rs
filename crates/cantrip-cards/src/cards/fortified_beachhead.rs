use cantrip_api::*;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

/// "{5}, {T}: Soldiers you control get +1/+1 until end of turn." (CR 611.2c)
fn soldiers_get_plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::subtype_you_control_get(g, item, Subtype::Soldier, 1, 1);
    Ok(())
}

/// "As this land enters, you may reveal a Soldier card from your hand. This land enters tapped unless you revealed a Soldier card
/// this way or you control a Soldier." (CR 614.1c-d, 614.12)
pub static CARD: CardDef = CardDef {
    enters: Some(lands::enters_tapped_unless_you_reveal_or_control::<{ lands::sub(Subtype::Soldier) }>),
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::White, Color::Blue]), "{T}: Add {W} or {U}."),
        ability(cost("{5}").and(TAP), soldiers_get_plus_one, "{5}, {T}: Soldiers you control get +1/+1 until end of turn."),
    ],
    ..oracle::FORTIFIED_BEACHHEAD
};
