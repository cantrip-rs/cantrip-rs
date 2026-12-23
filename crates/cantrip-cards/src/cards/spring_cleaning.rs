use cantrip_api::*;
use cantrip_mechanics::{clash, destroy_target, targets};
use cantrip_oracle as oracle;

/// "Destroy target enchantment. Clash with an opponent. If you win, destroy all enchantments your opponents control" (CR 701.8, 701.30).
/// The opponents' enchantments are gathered once, as the spell resolves, and destroyed together.
fn destroy_and_clash(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target(g, item, 0);
    if clash::with_an_opponent(g, item)?.won {
        let foes: Vec<PlayerId> = g.state().opponents(item.controller).collect();
        let enchantments: Vec<ObjectId> = foes
            .into_iter()
            .flat_map(|p| g.permanents_of(p))
            .filter(|&id| g.chars(id).is(CardType::Enchantment))
            .collect();
        g.destroy_all(&enchantments);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ENCHANTMENT], destroy_and_clash), ..oracle::SPRING_CLEANING };
