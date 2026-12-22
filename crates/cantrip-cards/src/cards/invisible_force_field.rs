use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Up to four target permanents you control gain indestructible until end of turn." The permanents are those chosen that are still
/// legal as it resolves (CR 608.2b), each gaining indestructible until end of turn (CR 611.2a, 702.12).
fn indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = targets::legal_objects(g, item);
    instruction(g, |g| {
        for permanent in chosen {
            effects::gain_indestructible_until_end_of_turn(g, item.object, permanent);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[up_to(4, targets::permanent_you_control_filter)], indestructible),
    rebound: true,
    ..oracle::INVISIBLE_FORCE_FIELD
};
