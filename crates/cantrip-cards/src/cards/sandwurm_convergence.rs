use cantrip_api::*;
use cantrip_mechanics::{statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Creatures with flying can't attack you or planeswalkers you control" (CR 508.1c): an attack restriction, asked of each
/// declared attacker. An attacker with flying may not attack the source's controller or a planeswalker they control.
fn flying_creatures_cant_attack_you(q: &dyn Query, asker: &Asker, attacker: ObjectId, at: Target) -> bool {
    !(q.chars(attacker).keywords.has(Keyword::Flying) && statics::attacks_you_or_your_planeswalker(q, asker, at))
}

/// The 5/5 green Wurm creature token (CR 111.4). Sandwurm Convergence makes it.
pub static WURM: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(5),
    toughness: Some(5),
    ..token!(Wurm)
};

/// "Create a 5/5 green Wurm creature token." (CR 111.1)
fn create_a_wurm(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &WURM, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOUR_END_STEP, create_a_wurm, "At the beginning of your end step, create a 5/5 green Wurm creature token.")],
    attack_rules: &[flying_creatures_cant_attack_you],
    ..oracle::SANDWURM_CONVERGENCE
};

pub static EXTRA: &[&CardDef] = &[&WURM];
