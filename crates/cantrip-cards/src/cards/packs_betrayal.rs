use cantrip_api::*;
use cantrip_mechanics::{effects, effects::gain_control_untap_haste, permanents_with_subtype_you_control, targets};
use cantrip_oracle as oracle;

/// "If you control a Wolf or Werewolf, scry 2." (CR 701.22, 608.2c): checked again as the spell resolves, after the creature has
/// come under your control, so a stolen Wolf counts. The subtypes are read through the words of this spell's text (CR 612.2).
/// Nothing at all if the target is no longer legal (CR 608.2b), so no scry either.
fn packs_betrayal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    gain_control_untap_haste(g, item);
    g.end_sentence();
    let you = item.controller;
    let wolf = g.words(item.object).subtype(Subtype::Wolf);
    let werewolf = g.words(item.object).subtype(Subtype::Werewolf);
    if permanents_with_subtype_you_control(g, you, wolf) == 0 && permanents_with_subtype_you_control(g, you, werewolf) == 0 {
        return Ok(());
    }
    effects::scry_two(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], packs_betrayal), ..oracle::PACKS_BETRAYAL };
