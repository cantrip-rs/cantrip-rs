use cantrip_api::*;
use cantrip_mechanics::chosen_type::enters_choosing_a_creature_type;
use cantrip_mechanics::{library, select, statics};
use cantrip_oracle as oracle;

const TEXT: &str = "As long as you control three or more legendary creatures, Kolvori gets +4/+2 and has vigilance.";

/// "As long as you control three or more legendary creatures, Kolvori ..." (CR 604.1): Kolvori itself, counted among them. The
/// bonus and vigilance are one effect (CR 613.6).
fn itself_while_you_control_three_legendary_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let you = q.controller(source);
    source == affected
        && q.state()
            .battlefield()
            .iter()
            .filter(|&&id| {
                let chars = q.chars(id);
                q.controller(id) == you && chars.is(CardType::Creature) && chars.supertypes.legendary
            })
            .count()
            >= 3
}

/// "Look at the top six cards of your library. You may reveal a legendary creature card from among them and put it into your hand.
/// Put the rest on the bottom of your library in a random order." (CR 401.4, 701.20a)
fn look_at_the_top_six(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_select(g, item.controller, item.object, 6, select::LEGENDARY_CREATURE_CARD, true, library::Rest::BottomRandom)?;
    Ok(())
}

pub static BACK: CardDef = CardDef {
    enters: Some(enters_choosing_a_creature_type),
    // With no type chosen the mana still pays for a legendary creature spell (the ruling).
    abilities: &[mana_ability(
        TAP,
        add(Mana::G).only_for(ManaRestriction::Subtypes(SubtypeSpells::CHOSEN_TYPE_CREATURE.or_spells(SpellKinds::LEGENDARY_CREATURE))),
        "{T}: Add {G}. Spend this mana only to cast a creature spell of the chosen type or a legendary creature spell.",
    )],
    ..oracle::THE_RINGHART_CREST
};

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, itself_while_you_control_three_legendary_creatures, statics::have_vigilance, TEXT),
        static_ability(Layer::PtModify, itself_while_you_control_three_legendary_creatures, statics::plus_pt::<4, 2>, TEXT).continues(),
    ],
    abilities: &[ability(
        cost("{1}{G}, {T}"),
        look_at_the_top_six,
        "{1}{G}, {T}: Look at the top six cards of your library. You may reveal a legendary creature card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
    )],
    back: Some(&BACK),
    ..oracle::KOLVORI_GOD_OF_KINSHIP
};
