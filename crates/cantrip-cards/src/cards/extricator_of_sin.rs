use cantrip_api::*;
use cantrip_mechanics::{effects, lands, select, statics, tokens, triggers, you_have_delirium};
use cantrip_oracle as oracle;

fn create_an_eldrazi_horror(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ELDRAZI_HORROR, 1)?;
    Ok(())
}

/// "You may sacrifice another permanent. If you do, create a 3/2 colorless Eldrazi Horror creature token." (CR 608.2d, 701.21a):
/// one only, chosen as the ability resolves.
fn may_sacrifice_another_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::may_sacrifice(g, item.controller, item.object, select::another_permanents(select::up_to(1)))?.is_empty() {
        create_an_eldrazi_horror(g, item)?;
    }
    Ok(())
}

fn non_eldrazi_creature(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    let chars = q.chars(id);
    chars.is(CardType::Creature) && !chars.has_subtype(q.words(asker.source).subtype(Subtype::Eldrazi))
}

pub static BACK: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ lands::sub(Subtype::Eldrazi) }>,
        statics::have_vigilance,
        "Eldrazi you control have vigilance.",
    )],
    abilities: &[ability(
        cost("{2}, {T}").and(sacrifice(1, non_eldrazi_creature)),
        create_an_eldrazi_horror,
        "{2}, {T}, Sacrifice a non-Eldrazi creature: Create a 3/2 colorless Eldrazi Horror creature token.",
    )],
    ..oracle::EXTRICATOR_OF_FLESH
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            may_sacrifice_another_permanent,
            "When this creature enters, you may sacrifice another permanent. If you do, create a 3/2 colorless Eldrazi Horror creature token.",
        ),
        triggered(
            triggers::YOUR_UPKEEP,
            effects::transform_self,
            "Delirium \u{2014} At the beginning of your upkeep, if there are four or more card types among cards in your graveyard, transform this creature.",
        )
        .condition(you_have_delirium),
    ],
    back: Some(&BACK),
    ..oracle::EXTRICATOR_OF_SIN
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_HORROR];
