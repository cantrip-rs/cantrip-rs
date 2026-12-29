use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Return all creatures to their owners' hands except for Krakens, Leviathans, Octopuses, and Serpents." (CR 400.3, 205.3m):
/// each creature on the battlefield as this resolves with none of the four creature types, the words read through this spell's
/// text (CR 612), a changeling having them all (CR 702.73a), returned together.
fn wave(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let spared = [Subtype::Kraken, Subtype::Leviathan, Subtype::Octopus, Subtype::Serpent].map(|s| words.subtype(s));
    let returning: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let c = g.chars(id);
            c.is(CardType::Creature) && !spared.iter().any(|&s| c.has_subtype(s))
        })
        .collect();
    g.return_to_hand(&returning);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], wave), ..oracle::WHELMING_WAVE };
