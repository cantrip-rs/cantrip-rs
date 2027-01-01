use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "If you control an Eldrazi Spawn, create three 0/1 colorless Eldrazi Spawn creature tokens. [...] Otherwise, create one of
/// those tokens." (CR 608.2c, 205.3m): a permanent with both creature types, both words read through the text (CR 612.2), asked
/// as this resolves (the ruling). It need not be a creature.
fn brood(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let (eldrazi, spawn) = (words.subtype(Subtype::Eldrazi), words.subtype(Subtype::Spawn));
    let has_one = g.permanents_of(item.controller).into_iter().any(|id| {
        let chars = g.chars(id);
        chars.has_subtype(eldrazi) && chars.has_subtype(spawn)
    });
    tokens::create(g, item.controller, &tokens::ELDRAZI_SPAWN, if has_one { 3 } else { 1 })?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], brood), ..oracle::BROOD_BIRTHING };

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
