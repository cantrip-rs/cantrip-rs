use cantrip_api::pay::{Act, Does, PayParts, PayRule, Take, Zones};
use cantrip_api::select::{Count, Selection};
use cantrip_api::*;
use cantrip_mechanics::{attach, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Unattach an Equipment from Captain America" (CR 701.3d, 118.3): one attached to him as the cost is paid, whoever controls it.
/// Its mana value (CR 202.3) is the damage he deals, divided as the ability is activated, before its costs are paid (CR 601.2d,
/// 601.5, 602.2b): which one it is is chosen before the division.
static UNATTACH_AN_EQUIPMENT: PayRule = PayRule {
    does: Does::new(Act::Unattach, Zones::BATTLEFIELD, Zones::NONE),
    takes: |q, p| {
        let mut from = attach::equipment_attached_to(q, p.asker.source);
        from.retain(|&id| p.passes(q, id));
        Take { from, rule: Selection::new(Count::Exactly(1)).called("Equipment"), slots: Vec::new() }
    },
    pay: |g, _, chosen| {
        for &equipment in chosen {
            g.unattach(equipment);
        }
        Ok(Some(chosen.to_vec()))
    },
    words: |_, _| String::from("Unattach an Equipment from Captain America"),
    divides: Some(|q, _, chosen| chosen.iter().map(|&equipment| q.mana_value(equipment)).sum()),
    ..PayRule::NOTHING
};

/// "Attach up to one target Equipment you control to Captain America" (CR 701.3a): nothing where none was chosen or it is no longer
/// legal (CR 608.2b); one that can't be attached to him stays where it is (CR 701.3b).
fn attach_equipment_to_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(equipment) = targets::object(g, item, 0) else { return Ok(()) };
    g.attach(equipment, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            Cost { parts: PayParts::one(&UNATTACH_AN_EQUIPMENT, 1), ..cost("{3}") },
            effects::damage_divided_among_targets,
            "Throw ... \u{2014} {3}, Unattach an Equipment from Captain America: He deals damage equal to that Equipment's mana value divided as you choose among one, two, or three targets.",
        )
        .targets(&[targets::ANY.between(1, 3)])
        .divide(Divide { total: TargetSpec::COUNTED, reads: None }),
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            attach_equipment_to_this,
            "... Catch \u{2014} At the beginning of combat on your turn, attach up to one target Equipment you control to Captain America.",
        )
        .targets(&[up_to_one(targets::EQUIPMENT_YOU_CONTROL.filter).labelled("Equipment to attach")]),
    ],
    ..oracle::CAPTAIN_AMERICA_FIRST_AVENGER
};
