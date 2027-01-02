use cantrip_api::*;
use cantrip_mechanics::kicker::was_kicked;
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Saproling creatures and other Treefolk creatures" (CR 205.3m): anyone's; Verdeloth himself only as a Saproling (the
/// 2013-06-07 ruling). Both types are words of this text (CR 612.2).
fn saprolings_and_other_treefolk(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let words = q.words(source);
    so_far.is(CardType::Creature)
        && (so_far.has_subtype(words.subtype(Subtype::Saproling)) || (affected != source && so_far.has_subtype(words.subtype(Subtype::Treefolk))))
}

/// "Create X 1/1 green Saproling creature tokens" (CR 111.1): X is the one Verdeloth was kicked with (CR 107.3m), all made
/// together.
fn create_x_saprolings(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).x as u32;
    tokens::create(g, item.controller, &tokens::SAPROLING, x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{X}")),
    statics: &[static_ability(
        Layer::PtModify,
        saprolings_and_other_treefolk,
        plus_pt::<1, 1>,
        "Saproling creatures and other Treefolk creatures get +1/+1.",
    )],
    abilities: &[triggered(triggers::THIS_ENTERS, create_x_saprolings, "When Verdeloth enters, if it was kicked, create X 1/1 green Saproling creature tokens.")
        .condition(was_kicked)],
    ..oracle::VERDELOTH_THE_ANCIENT
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
