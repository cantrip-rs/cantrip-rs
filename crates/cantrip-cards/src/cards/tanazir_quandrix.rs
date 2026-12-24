use cantrip_api::*;
use cantrip_mechanics::{double, effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "BasePowerToughnessEqualToThis",
    "have the base power and toughness of other creatures you control become equal to Tanazir Quandrix's power and toughness until end of turn?",
    "Chosen as Tanazir Quandrix's attack trigger resolves",
    "Set base power and toughness",
    "Don't",
);

/// "You may have the base power and toughness of other creatures you control become equal to Tanazir Quandrix's power and toughness
/// until end of turn" (CR 611.2c, 613.4b): Tanazir's power and toughness are read once as this resolves, as they last were if it
/// has left the battlefield (CR 608.2h), and set in layer 7b for the other creatures its controller has at that moment, so
/// counters and pumps on them still count on top. No creature that enters later changes.
fn others_base_pt_becomes_this_ones(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    let this = g.chars(item.object);
    let (Some(power), Some(toughness)) = (this.power, this.toughness) else { return Ok(()) };
    let others: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| id != item.object && g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for creature in others {
            g.add_effect(item.object, creature, EffectKind::SetPt(power, toughness), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            double::plus_one_counters_on_target,
            "When Tanazir Quandrix enters, double the number of +1/+1 counters on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        triggered(
            triggers::THIS_ATTACKS,
            others_base_pt_becomes_this_ones,
            "Whenever Tanazir Quandrix attacks, you may have the base power and toughness of other creatures you control become equal to Tanazir Quandrix's power and toughness until end of turn.",
        ),
    ],
    ..oracle::TANAZIR_QUANDRIX
};
