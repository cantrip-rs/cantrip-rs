use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "If you control no Thopters other than this creature" (CR 603.4): asked at the upkeep and again as the ability resolves,
/// of any permanent with the creature type, not only tokens of this kind (the ruling).
fn no_other_thopters(q: &dyn Query, asker: &Asker) -> bool {
    let thopter = q.words(asker.source).subtype(Subtype::Thopter);
    !q.permanents_of(asker.controller).into_iter().any(|id| id != asker.source && q.chars(id).has_subtype(thopter))
}

/// "Return this creature to its owner's hand and create five 1/1 colorless Thopter artifact creature tokens with flying":
/// the card goes to its owner's hand (nothing if it has left), the tokens are the controller's either way.
fn return_this_and_create_five_thopters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.return_to_hand(&[item.object]);
    tokens::create(g, item.controller, &tokens::THOPTER, 5)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        return_this_and_create_five_thopters,
        "At the beginning of your upkeep, if you control no Thopters other than this creature, return this creature to its owner's hand and create five 1/1 colorless Thopter artifact creature tokens with flying.",
    )
    .condition(no_other_thopters)],
    ..oracle::THOPTER_ASSEMBLY
};

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER];
