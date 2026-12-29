use cantrip_api::*;
use cantrip_mechanics::{each_player_keeps, one_of_each_type};
use cantrip_oracle as oracle;

/// "An artifact, a creature, an enchantment, and a planeswalker", the types in the order they are printed.
const KINDS: &[CardType] = &[CardType::Artifact, CardType::Creature, CardType::Enchantment, CardType::Planeswalker];

/// "For each player, you choose from among the permanents that player controls an artifact, a creature, an enchantment, and a
/// planeswalker. Then each player sacrifices all other nonland permanents they control." (CR 101.4, 701.21a): the spell's
/// controller chooses for everyone, from all their permanents (an artifact land or a land creature may be chosen as such), one
/// permanent may be chosen for several types (the ruling), and everything is sacrificed at once, each by its controller.
/// No land is sacrificed, chosen or not.
fn arrogance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_player_keeps(
        g,
        |_| true,
        |g, _, theirs| {
            let mut kept = one_of_each_type(g, item.controller, item.object, KINDS, theirs)?;
            kept.extend(theirs.iter().copied().filter(|&id| g.chars(id).is(CardType::Land)));
            Ok(kept)
        },
    )
}

pub static CARD: CardDef = CardDef { spell: spell(&[], arrogance), ..oracle::TRAGIC_ARROGANCE };
