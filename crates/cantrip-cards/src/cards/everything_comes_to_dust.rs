use cantrip_api::*;
use cantrip_mechanics::statics::shares_creature_type;
use cantrip_oracle as oracle;

/// The subtypes of each creature that convoked `spell` (CR 702.51c, 608.2h): as it is now if it is still on the battlefield and still a
/// creature, and as it last existed there if it has left, which counts as a creature that convoked the spell all the same.
fn subtypes_of_convoking_creatures(q: &dyn Query, spell: ObjectId) -> Vec<SubtypeSet> {
    q.history()
        .convoked(spell)
        .filter_map(|c| {
            if is_live(q, c) {
                let chars = q.chars(c);
                (q.is_on_battlefield(c) && chars.is(CardType::Creature)).then_some(chars.subtypes)
            } else {
                q.state().last_known(c).filter(|l| l.types.has(CardType::Creature)).map(|l| l.subtypes)
            }
        })
        .collect()
}

/// "Exile all creatures except those that share a creature type with a creature that convoked this spell, all artifacts, and all
/// enchantments." (CR 406.2, 205.3m): one set, exiled at once. The exception is for creatures only: an artifact or an enchantment
/// that is also a creature goes whatever type it shares.
fn exile_all_but_convokers_types(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let q: &dyn Query = g;
    let convokers = subtypes_of_convoking_creatures(q, item.object);
    let is_exiled = |&id: &ObjectId| {
        let chars = q.chars(id);
        let excepted = || convokers.iter().any(|&subtypes| shares_creature_type(subtypes, chars.subtypes));
        chars.is(CardType::Artifact) || chars.is(CardType::Enchantment) || (chars.is(CardType::Creature) && !excepted())
    };
    let exiled: Vec<ObjectId> = q.state().battlefield().iter().copied().filter(is_exiled).collect();
    g.exile_all(&exiled);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], exile_all_but_convokers_types), ..oracle::EVERYTHING_COMES_TO_DUST };
