use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy all creatures that aren't enchanted. They can't be regenerated." (CR 303.4b, 701.19c): a creature with an Aura
/// attached, whoever controls the Aura, is left; the others are destroyed at once.
fn destroy_unenchanted(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> =
        effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| !targets::is_enchanted(g, id)).collect();
    g.destroy_all_no_regen(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], destroy_unenchanted), ..oracle::WINDS_OF_RATH };
