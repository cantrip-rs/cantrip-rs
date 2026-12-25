use cantrip_api::*;
use cantrip_mechanics::triggers::{self, THIS_ENTERS};
use cantrip_mechanics::{statics, tokens};
use cantrip_oracle as oracle;

/// "The first spell you cast each turn that mana from a Treasure was spent to cast" (CR 601.2h, 106.3): a spell this permanent's
/// controller cast with mana from a Treasure, with no other such spell of theirs before it this turn. Spells cast without such
/// mana don't count, and one cast before this permanent was there does.
fn first_treasure_spell_you_cast_this_turn(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let (you, history) = (view.state().obj(source).controller, view.history());
    let with_a_treasure = |spell: ObjectId| history.mana_from_spent_to_cast(spell, SourceKind::Treasure) > 0;
    statics::spell_you_cast(view, source, affected)
        && with_a_treasure(affected)
        && history.casts_by(you).find(|c| with_a_treasure(c.spell)).is_none_or(|first| first.spell == affected)
}

pub static CARD: CardDef = CardDef {
    mana_told_apart: ManaAsked::from(SourceKind::Treasure),
    abilities: &[triggered(
        THIS_ENTERS,
        tokens::create_two_treasures,
        "When this enchantment enters, create two Treasure tokens. (They're artifacts with \"{T}, Sacrifice this token: Add one mana of any color.\")",
    )],
    delayed: &[triggers::CASCADE],
    statics: &[static_ability(
        Layer::Ability,
        first_treasure_spell_you_cast_this_turn,
        statics::grant_delayed_ability,
        "The first spell you cast each turn that mana from a Treasure was spent to cast has cascade.",
    )
    .everywhere()],
    ..oracle::RAIN_OF_RICHES
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
