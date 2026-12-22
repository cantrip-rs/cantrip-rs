use cantrip_api::*;
use cantrip_mechanics::{library, sacrifice_chosen, select};
use cantrip_oracle as oracle;

/// "Sacrifice a creature. Return up to X cards from your graveyard to your hand, where X is the number of colors that creature
/// was. Exile this card." The sacrifice is part of the effect, not a cost, and isn't optional; the colors are the creature's as
/// it last existed on the battlefield (CR 608.2h). The cards aren't targeted, so the sacrificed creature may be one of them. With
/// no creature sacrificed, X is 0.
fn bound(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let left = sacrifice_chosen(g, item.controller, item.object, 1, |c| c.is(CardType::Creature))?;
    let colors = left.permanents().first().map_or(0, |&creature| g.chars(creature).colors.0.count_ones());
    library::return_a_card_from_your_graveyard(g, item, select::cards(select::up_to(colors)))?;
    g.exile_all(&[item.object]);
    Ok(())
}

pub static BOUND: CardDef = CardDef { spell: spell(&[], bound), ..oracle::BOUND };

/// "Other spells you control" (CR 611.2c): asked of each spell that would be countered, so it takes in one cast later this turn.
fn other_spells_you_control(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    id != asker.source && q.obj(id).controller == asker.controller
}

/// "Other spells you control can't be countered this turn. Draw a card."
fn determined(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_lasting_rule(item, 0, Target::None, Duration::EndOfTurn);
    g.draw(item.controller, 1);
    Ok(())
}

pub static DETERMINED: CardDef = CardDef {
    spell: spell(&[], determined),
    lasting_rules: &[LastingRule {
        text: "Other spells you control can't be countered this turn.",
        rule: LastingRuleKind::CantBeCountered,
        applies: other_spells_you_control,
    }],
    ..oracle::DETERMINED
};

pub static CARD: CardDef = CardDef { split: Some((&BOUND, &DETERMINED)), ..oracle::BOUND_DETERMINED };

pub static EXTRA: &[&CardDef] = &[&BOUND, &DETERMINED];
