use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::history::creatures_attacked_with;
use cantrip_mechanics::lands::enters_tapped_unless_you_control_a_legendary_creature;
use cantrip_oracle as oracle;

/// "Activate only if you attacked with two or more creatures this turn" (CR 508.1, 602.1b): the creatures the ability's controller
/// declared as attackers this turn, each counted once; one put onto the battlefield attacking was never declared.
fn you_attacked_with_two_or_more_creatures(q: &dyn Query, me: &Asker) -> bool {
    creatures_attacked_with(q, me.controller) >= 2
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_tapped_unless_you_control_a_legendary_creature),
    abilities: &[
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
        // "Activate only if ..." is an activation instruction (CR 602.1b): checked as the ability is activated (CR 602.5), never
        // again as it resolves.
        ability(cost("{1}{W}").and(TAP), |g, item| effects::draw(g, item, 1), "{1}{W}, {T}: Draw a card. Activate only if you attacked with two or more creatures this turn.")
            .condition(you_attacked_with_two_or_more_creatures),
    ],
    ..oracle::MINAS_TIRITH
};
