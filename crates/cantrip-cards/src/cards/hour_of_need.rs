use cantrip_api::*;
use cantrip_mechanics::{strive, targets};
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
/// flying." (CR 406.2, 608.2b, 608.2h, 111.2): the creatures still legal targets are exiled together, then for each that did reach exile,
/// a token creature too, the player who last controlled it creates a Sphinx, all the Sphinxes at once.
fn sphinxes_for_the_exiled(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    let exiled = g.exile_all(&creatures);
    let sphinx = g.card_id(&SPHINX_4_4);
    let sphinxes: Vec<(CardId, PlayerId)> = creatures
        .into_iter()
        .filter(|&creature| g.obj(creature).became.is_some_and(|card| exiled.contains(&card)))
        .map(|creature| (sphinx, g.controller(creature)))
        .collect();
    g.create_tokens_together(&sphinxes)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Strive — This spell costs {1}{U} more to cast for each target beyond the first." (CR 207.2c, 601.2f)
    own_cost_changes: &[|_, _, _, _, targets| strive::more_for_each_target_beyond_the_first(targets, mana("{1}{U}"))],
    spell: spell(&[targets::CREATURE.between(0, TargetSpec::ANY_NUMBER)], sphinxes_for_the_exiled),
    ..oracle::HOUR_OF_NEED
};

pub static EXTRA: &[&CardDef] = &[&SPHINX_4_4];
