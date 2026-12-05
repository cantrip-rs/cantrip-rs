use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Destroy all creatures with power 3 or greater. Then create a Food token for each creature you control."
///
/// The first sentence: each creature's power is read through the layers as the spell resolves (CR 608.2h), whoever
/// controls it, and they are destroyed at once by one instruction (CR 701.8a); indestructible and regeneration are the
/// verb's. "Then" begins a second instruction (CR 608.2c), so the creatures the caster controls are counted after the
/// destruction - one that survived it (indestructible, regenerated) counts, one destroyed does not - and the Food tokens
/// (CR 111.10b) are created together, as one event.
fn resolve(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&id| g.chars(id).power.is_some_and(|p| p >= 3))
        .collect();
    g.destroy_all(&doomed);
    g.end_sentence();
    let count = cantrip_mechanics::creatures_you_control(g, item.controller) as u32;
    tokens::create_by_rule(g, item.controller, &tokens::FOOD, count, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], resolve), ..oracle::THE_BATTLE_OF_BYWATER };

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
