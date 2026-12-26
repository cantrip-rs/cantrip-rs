use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "+1: Until your next turn, up to one target creature gets -3/-0 and its activated abilities can't be activated." Mana abilities are
/// activated abilities too (CR 605.1a); one sentence, so one effect with one duration.
fn hinder(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        let until = Duration::UntilNextTurnOf(item.controller);
        instruction(g, |g| {
            g.add_effect(item.object, creature, EffectKind::Pump(-3, 0), until);
            g.add_effect(item.object, creature, EffectKind::CantActivateAbilities, until);
        });
    }
    Ok(())
}

fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

/// "Your opponents": the opponents of the emblem's controller (CR 109.5, 114.2).
fn is_an_opponent(q: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    q.state().opponents(asker.controller).any(|opponent| opponent == player)
}

fn any_permanent(_: &dyn Query, _: &Asker, _: ObjectId) -> bool {
    true
}

pub static EMBLEM: CardDef = CardDef {
    name: "Dovin Baan emblem",
    has_cost: false,
    untap_limits: &[UntapLimit { applies: is_an_opponent, permanents: any_permanent, amount: 2 }],
    text: "Your opponents can't untap more than two permanents during their untap steps.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), hinder, "+1: Until your next turn, up to one target creature gets -3/-0 and its activated abilities can't be activated.").targets(&[targets::CREATURE.optional()]),
        ability(loyalty(-1), effects::gain_life_then_draw::<2, 1>, "\u{2212}1: You gain 2 life and draw a card."),
        ability(loyalty(-7), emblem, "\u{2212}7: You get an emblem with \"Your opponents can't untap more than two permanents during their untap steps.\""),
    ],
    ..oracle::DOVIN_BAAN
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
