use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target non-Aura enchantment" (CR 115.1, 205.3h): judged again as the spell resolves. "Aura" is a word of this card (CR 612.2).
fn non_aura_enchantment(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && {
        let chars = q.chars(id);
        chars.is(CardType::Enchantment) && !chars.has_subtype(q.words(asker.source).subtype(Subtype::Aura))
    })
}

static MODAL: ModalDef = modes(&[
    mode(effects::untap_targets, "Untap target permanent.").targets(&[targets::PERMANENT]),
    mode(effects::destroy_first_target, "Destroy target non-Aura enchantment.").targets(&[target(non_aura_enchantment)]),
    mode(effects::first_target_loses_flying, "Target creature loses flying until end of turn.").targets(&[targets::CREATURE]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::EMERALD_CHARM };
