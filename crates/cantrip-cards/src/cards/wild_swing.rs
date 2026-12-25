use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Target nonenchantment permanent" (CR 115.1): a permanent on the battlefield that is not an enchantment. Only Wild
/// Swing prints it.
fn nonenchantment_permanent(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && !q.chars(id).is(CardType::Enchantment))
}

const NONENCHANTMENT_PERMANENT: TargetSpec = target(nonenchantment_permanent);

/// "Choose three target nonenchantment permanents. Destroy one of them at random." (CR 115.3, 608.2b, 701.8a): the random choice
/// is made as the spell resolves, among the targets still legal then; the last one legal is destroyed without a choice.
fn destroy_one_of_them_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let still_legal = targets::legal_objects(g, item);
    if let Some(doomed) = library::random_of(g, &still_legal) {
        g.destroy(doomed);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[NONENCHANTMENT_PERMANENT.between(3, 3)], destroy_one_of_them_at_random),
    ..oracle::WILD_SWING
};
