use cantrip_api::*;
use cantrip_mechanics::{effects, pump, triggers};
use cantrip_oracle as oracle;

/// "Other Humans you control get +1/+1 and gain lifelink until end of turn." (CR 611.2, 611.2c): the Humans its controller controls
/// as it resolves but itself, and no Human that enters later. Human is a word of its text (CR 612).
fn other_humans_you_control_get_and_gain_lifelink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let human = g.words(item.object).subtype(Subtype::Human);
    let humans: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| id != item.object && g.chars(id).has_subtype(human)).collect();
    instruction(g, |g| {
        for id in humans {
            pump(g, item.object, id, 1, 1);
            effects::gain_lifelink_until_end_of_turn(g, item.object, id);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        other_humans_you_control_get_and_gain_lifelink,
        "When this creature enters, other Humans you control get +1/+1 and gain lifelink until end of turn.",
    )],
    ..oracle::HERONS_GRACE_CHAMPION
};
