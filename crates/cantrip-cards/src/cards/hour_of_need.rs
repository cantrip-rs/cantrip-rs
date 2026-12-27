use cantrip_api::*;
use cantrip_mechanics::{strive, targets, tokens};
use cantrip_oracle as oracle;

/// The 4/4 blue Sphinx creature token with flying it makes (CR 111.4).
pub static SPHINX_4_4: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Sphinx)
};

/// "Exile any number of target creatures. For each creature exiled this way, its controller creates a 4/4 blue Sphinx creature token with
/// flying."
fn sphinxes_for_the_exiled(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::exile_targets_each_controller_creates(g, item, &SPHINX_4_4)
}

pub static CARD: CardDef = CardDef {
    // "Strive — This spell costs {1}{U} more to cast for each target beyond the first." (CR 207.2c, 601.2f)
    own_cost_changes: &[|_, _, _, _, targets| strive::more_for_each_target_beyond_the_first(targets, mana("{1}{U}"))],
    spell: spell(&[targets::CREATURE.between(0, TargetSpec::ANY_NUMBER)], sphinxes_for_the_exiled),
    ..oracle::HOUR_OF_NEED
};

pub static EXTRA: &[&CardDef] = &[&SPHINX_4_4];
