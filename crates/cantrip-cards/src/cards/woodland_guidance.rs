use cantrip_api::*;
use cantrip_mechanics::{clash, effects, targets};
use cantrip_oracle as oracle;

/// "Return target card from your graveyard to your hand. Clash with an opponent. If you win, untap all Forests you control. Exile
/// Woodland Guidance" (CR 400.3, 701.26b, 701.30): the Forests untapped are those you control as the spell resolves, together.
/// "Forest" is read through the words of the spell, which a text-changing effect may have replaced (CR 612.1).
fn return_clash_untap_forests_and_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    if clash::with_an_opponent(g, item)?.won {
        let forest = g.words(item.object).subtype(Subtype::Forest);
        let forests: Vec<ObjectId> = g
            .permanents_of(item.controller)
            .into_iter()
            .filter(|&id| g.chars(id).has_subtype(forest))
            .collect();
        g.untap_together(&forests);
    }
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef =
    CardDef { spell: spell(&[targets::CARD_IN_YOUR_GRAVEYARD], return_clash_untap_forests_and_exile), ..oracle::WOODLAND_GUIDANCE };
