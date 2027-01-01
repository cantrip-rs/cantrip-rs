use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, reconfigure, statics};
use cantrip_oracle as oracle;

const TEXT: &str = "Equipped creature has flying and \"You can't lose the game and your opponents can't win the game.\"";

/// Flying and the quoted ability, one effect in one layer (CR 613.1f).
fn flying_and_the_game_rule(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_flying(view, source, chars);
    statics::grant_delayed_ability(view, source, chars);
}

/// The quoted ability is the equipped creature's: "you" in it is that creature's controller.
pub static CARD: CardDef = CardDef {
    abilities: &[
        reconfigure::attach(mana("{5}"), "Reconfigure {5} ({5}: Attach this permanent to another target creature you control. Reconfigure only as a sorcery.)"),
        reconfigure::unattach(mana("{5}"), "Reconfigure {5} ({5}: Unattach this permanent. Reconfigure only if it is attached to a creature and only as a sorcery.)"),
    ],
    statics: &[
        reconfigure::NOT_A_CREATURE_WHILE_ATTACHED,
        static_ability(Layer::Ability, attached_object, flying_and_the_game_rule, TEXT),
    ],
    delayed: &[granted_game_end_rule(
        statics::you_cant_lose_the_game,
        statics::your_opponents_cant_win_the_game,
        "You can't lose the game and your opponents can't win the game.",
    )],
    reconfigure: true,
    ..oracle::CLOUDSTEEL_KIRIN
};
