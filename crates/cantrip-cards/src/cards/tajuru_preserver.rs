use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Spells and abilities your opponents control can't cause you to sacrifice permanents." (CR 101.2, 701.21): refused only where
/// an opponent's spell or ability would make this permanent's controller sacrifice. Costs that player pays, and what their own
/// spells and abilities instruct, are untouched (the rulings), and discarding and searching are not named.
fn opponents_cant_make_you_sacrifice(_: &dyn Query, asker: &Asker, causer: PlayerId, player: PlayerId, kind: CauseKind) -> bool {
    !(kind == CauseKind::Sacrifice && player == asker.controller && causer != asker.controller)
}

pub static CARD: CardDef = CardDef { cause_rules: &[opponents_cant_make_you_sacrifice], ..oracle::TAJURU_PRESERVER };
