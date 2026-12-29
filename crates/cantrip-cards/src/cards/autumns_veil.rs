use cantrip_api::*;
use cantrip_mechanics::lasting_rules::creatures_you_control;
use cantrip_oracle as oracle;

/// The colors as printed: the engine reads them in the words of the resolved Autumn's Veil (CR 612.2, `LastingRuleKind`).
const BLUE_OR_BLACK: ColorSet = ColorSet::of(Color::Blue).with(Color::Black);

/// "Spells you control": judged on who controls the spell as a blue or black spell would counter it, cast before or after Autumn's Veil
/// resolved alike (CR 611.2c; the ruling).
fn spells_you_control(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    q.obj(id).controller == asker.controller
}

/// The one sentence is two rules for the turn, begun together. Both are about spells alone: an ability of a blue or black source
/// still counters and still targets (the ruling).
fn autumns_veil(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        g.add_lasting_rule(item, 0, Target::None, Duration::EndOfTurn);
        g.add_lasting_rule(item, 1, Target::None, Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], autumns_veil),
    lasting_rules: &[
        LastingRule {
            text: "Spells you control can't be countered by blue or black spells this turn.",
            rule: LastingRuleKind::CantBeCounteredBySpellsOf(BLUE_OR_BLACK),
            applies: spells_you_control,
        },
        LastingRule {
            text: "Creatures you control can't be the targets of blue or black spells this turn.",
            rule: LastingRuleKind::CantBeTargetedBySpellsOf(BLUE_OR_BLACK),
            applies: creatures_you_control,
        },
    ],
    ..oracle::AUTUMNS_VEIL
};
