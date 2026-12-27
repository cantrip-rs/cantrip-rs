use cantrip_api::*;
use cantrip_mechanics::{devoid, mana, tokens};
use cantrip_oracle as oracle;

/// "When you cast this spell, if {C} was spent to cast it" (CR 603.4, 107.4c): colorless mana really spent on any part of its cost.
fn cast_with_colorless_mana(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if *spell == source && q.obj(source).spent.get(Mana::C) >= 1 => Fired::PLAIN,
        _ => None,
    }
}

pub static BACK: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[mana_ability(TAP, add_one_of(&[Color::Green, Color::Blue]), "{T}: Add {G} or {U}.")],
    ..oracle::DROWNED_JUNGLE
};

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        when_this_spell_is_cast(cast_with_colorless_mana),
        tokens::create_eldrazi_spawns::<2>,
        "When you cast this spell, if {C} was spent to cast it, create two 0/1 colorless Eldrazi Spawn creature tokens with \"Sacrifice this token: Add {C}.\"",
    )],
    back: Some(&BACK),
    ..oracle::DROWNER_OF_TRUTH
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
