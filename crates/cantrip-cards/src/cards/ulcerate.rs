use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -3/-3 until end of turn. You lose 3 life." (CR 611.2a): the life is lost by the caster, whoever controls
/// the creature, and not at all if the creature is no longer a legal target as the spell resolves (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<-3, -3>(g, item)?;
    g.end_sentence();
    effects::you_lose_life::<3>(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::ULCERATE };
