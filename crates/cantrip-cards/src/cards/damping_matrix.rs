use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Activated abilities of artifacts and creatures can't be activated unless they're mana abilities." (CR 602.5, 605.1a, 109.2):
/// only artifact and creature permanents, whoever controls them; abilities of cards in other zones are not affected.
fn only_mana_abilities_of_artifacts_and_creatures(q: &dyn Query, _: &Asker, _: PlayerId, source: ObjectId, ability: &ActivatedDef) -> bool {
    ability.is_mana_ability() || !q.is_on_battlefield(source) || {
        let chars = q.chars(source);
        !chars.is(CardType::Artifact) && !chars.is(CardType::Creature)
    }
}

pub static CARD: CardDef = CardDef { activation_rules: &[only_mana_abilities_of_artifacts_and_creatures], ..oracle::DAMPING_MATRIX };
