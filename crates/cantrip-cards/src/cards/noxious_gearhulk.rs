use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const DESTROY: Question = Question::new("Destroy", "destroy the targeted creature?", "If it is destroyed, you gain life equal to its toughness", "Destroy it", "Don't destroy");

/// "You may destroy another target creature. If a creature is destroyed this way, you gain life equal to its toughness." (CR 701.8,
/// 608.2b, 608.2h): the "may" is asked as it resolves; nothing is gained if it wasn't destroyed (indestructible, regenerated), and
/// the toughness is as it last existed on the battlefield (the rulings).
fn may_destroy_then_gain_its_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&DESTROY))? {
        return Ok(());
    }
    if g.destroy_all(&[creature]).is_empty() {
        return Ok(());
    }
    g.end_sentence();
    effects::gain_life_equal_to_toughness_of(g, item.controller, creature)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        may_destroy_then_gain_its_toughness,
        "When this creature enters, you may destroy another target creature. If a creature is destroyed this way, you gain life equal to its toughness.",
    )
    .targets(&[targets::OTHER_CREATURE])],
    ..oracle::NOXIOUS_GEARHULK
};
