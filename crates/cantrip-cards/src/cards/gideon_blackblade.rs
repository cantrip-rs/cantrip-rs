use cantrip_api::*;
use cantrip_mechanics::statics::{base_pt, have_indestructible, itself_during_your_turn};
use cantrip_mechanics::{effects, prevention, targets};
use cantrip_oracle as oracle;

/// "Gideon Blackblade is a ... Human Soldier creature ... that's still a planeswalker" (CR 205.1b, 613.1d): the card type and the two
/// creature types are added to what he is, the creature types words of this text (CR 612.2).
fn human_soldier_too(view: &dyn LayerQuery, gideon: ObjectId, chars: &mut Chars) {
    chars.types = chars.types.with(CardType::Creature);
    for subtype in [Subtype::Human, Subtype::Soldier] {
        chars.subtypes = chars.subtypes.with(view.words(gideon).subtype(subtype));
    }
}

/// "All damage that would be dealt to Gideon Blackblade during your turn" (CR 615.1, 102.1).
fn damage_to_him_during_your_turn(q: &dyn Query, asker: &Asker, damage: &DamageEvent) -> bool {
    q.state().turn.active == asker.controller && prevention::damage_to_this(q, asker, damage)
}

/// "Up to one other target creature you control gains your choice of ..." (CR 608.2d): chosen as the ability resolves.
fn gains_your_choice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::gain_your_choice_until_end_of_turn(g, item, &CARD, creature, &[Keyword::Vigilance, Keyword::Lifelink, Keyword::Indestructible])
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            gains_your_choice,
            "+1: Up to one other target creature you control gains your choice of vigilance, lifelink, or indestructible until end of turn.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL.optional()]),
        ability(loyalty(-6), effects::exile_first_target, "\u{2212}6: Exile target nonland permanent.").targets(&[targets::NONLAND_PERMANENT]),
    ],
    labels: &["Vigilance", "Lifelink", "Indestructible"],
    statics: &[
        static_ability(
            Layer::Type,
            itself_during_your_turn,
            human_soldier_too,
            "During your turn, Gideon Blackblade is a 4/4 Human Soldier creature with indestructible that's still a planeswalker.",
        ),
        static_ability(Layer::Ability, itself_during_your_turn, have_indestructible, "During your turn, Gideon Blackblade has indestructible.")
            .continues(),
        static_ability(Layer::PtSet, itself_during_your_turn, base_pt::<4, 4>, "During your turn, Gideon Blackblade is a 4/4.").continues(),
    ],
    preventions: &[PreventionDef {
        hint: "prevents the damage",
        applies: damage_to_him_during_your_turn,
        amount: PreventionAmount::All,
        then: None,
    }],
    ..oracle::GIDEON_BLACKBLADE
};
