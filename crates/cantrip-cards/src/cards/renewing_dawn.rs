use cantrip_api::*;
use cantrip_mechanics::{effects, lands, permanents_with_subtype_you_control, targets};
use cantrip_oracle as oracle;

/// "You gain 2 life for each Mountain target opponent controls" (CR 119.3, 608.2b, 608.2c): the Mountains the chosen opponent
/// controls as the spell resolves, the subtype read through the words of this card's text (CR 612.2). An opponent who is no longer
/// a legal target ends the spell first, so none is counted for them.
fn gain_2_life_for_each_mountain_target_opponent_controls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let mountain = lands::word(g, item.object, lands::sub(Subtype::Mountain));
    let mountains = permanents_with_subtype_you_control(g, opponent, mountain) as i32;
    effects::gain_life(g, item, 2 * mountains)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], gain_2_life_for_each_mountain_target_opponent_controls),
    ..oracle::RENEWING_DAWN
};
