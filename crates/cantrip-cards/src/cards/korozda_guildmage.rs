use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "A nontoken creature" (CR 111.1): a creature card that is not a token, as the sacrifice cost chooses it.
fn nontoken_creature(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    !q.obj(id).token && q.chars(id).is(CardType::Creature)
}

/// "Create X 1/1 green Saproling creature tokens, where X is the sacrificed creature's toughness": the creature is read as it last
/// was on the battlefield (CR 608.2h), so its toughness counts as it stood when it was sacrificed, as Witch's Oven reads it.
fn make_saprolings(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.cost_objects(item).first().map_or(0, |&c| g.chars(c).toughness.unwrap_or(0).max(0));
    tokens::create(g, item.controller, &tokens::SAPROLING, x as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}{B}{G}"),
            |g, item| effects::target_creature_gets_and_gains(g, item, 1, 1, Keyword::Intimidate),
            "{1}{B}{G}: Target creature gets +1/+1 and gains intimidate until end of turn.",
        )
        .targets(&[targets::CREATURE]),
        ability(
            cost("{2}{B}{G}").and(sacrifice(1, nontoken_creature)),
            make_saprolings,
            "{2}{B}{G}, Sacrifice a nontoken creature: Create X 1/1 green Saproling creature tokens, where X is the sacrificed creature's toughness.",
        ),
    ],
    ..oracle::KOROZDA_GUILDMAGE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
