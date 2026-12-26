use serde::{Deserialize, Serialize};

use crate::agents::deep_architect::{classify_brief_complexity, select_reasoning_provider};
use crate::agents::json_extract::extract_json_object;
use crate::error::{CoreError, CoreResult};
use crate::llm::{LlmBackend, LlmRequest, ProviderKind};
use crate::model::{
    deserialize_string_lenient, deserialize_string_or_vec, TeamMember,
};

/// Option proposée pour une question de cadrage interactive (style Claude Code).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveryOption {
    #[serde(deserialize_with = "deserialize_string_lenient")]
    pub label: String,
    #[serde(default)]
    pub recommended: bool,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub impact: String,
}

/// Question de cadrage structurée (1 option recommandée + alternatives + champ libre).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveryQuestion {
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub id: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub category: String,
    #[serde(deserialize_with = "deserialize_string_lenient")]
    pub question: String,
    #[serde(default)]
    pub multi_select: bool,
    #[serde(default)]
    pub options: Vec<DiscoveryOption>,
    #[serde(default = "default_true")]
    pub allow_custom: bool,
}

fn default_true() -> bool {
    true
}

/// Réponse validée par l'utilisateur à une question de cadrage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveryAnswer {
    pub question_id: String,
    pub question: String,
    #[serde(default)]
    pub selected_options: Vec<String>,
    #[serde(default)]
    pub custom_answer: String,
}

/// Résultat d'un tour de cadrage interactif avant génération d'architecture.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveryRound {
    #[serde(default)]
    pub ready_to_build: bool,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub summary: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub detected_complexity: String,
    #[serde(default)]
    pub questions: Vec<DiscoveryQuestion>,
    #[serde(default, deserialize_with = "deserialize_string_or_vec")]
    pub assumptions: Vec<String>,
}

/// Exécute un tour de cadrage interactif (style Claude Code) : analyse le besoin brut et les
/// réponses déjà fournies, identifie les zones floues (règles métier, architecture, paiements,
/// devis/TJM) et propose 3 à 5 questions structurées avec option recommandée + alternatives + libre.
pub async fn run_discovery_round(
    llm: &dyn LlmBackend,
    raw_need: &str,
    previous_answers: &[DiscoveryAnswer],
    preferred_provider: Option<ProviderKind>,
) -> CoreResult<DiscoveryRound> {
    let trimmed = raw_need.trim();
    if trimmed.len() < 8 {
        return Err(CoreError::InvalidInput(
            "Décrivez votre besoin logiciel en au moins une phrase claire.".to_string(),
        ));
    }

    let tier = classify_brief_complexity(trimmed);
    let provider = select_reasoning_provider(llm, preferred_provider);

    let prev_section = if previous_answers.is_empty() {
        "Aucune réponse précédente (premier tour de cadrage).".to_string()
    } else {
        previous_answers
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let mut parts = a.selected_options.clone();
                if !a.custom_answer.trim().is_empty() {
                    parts.push(format!("Personnalisé : {}", a.custom_answer.trim()));
                }
                format!("{}. {} -> {}", i + 1, a.question, parts.join(" | "))
            })
            .collect::<Vec<_>>()
            .join("\n")
    };

    let system_prompt = format!(
        "Tu es l'Architecte Consultant Principal de SunuArchi (cadrage interactif avant conception).\n\
         Ton rôle : détecter les zones d'ombre techniques, métier et commerciales (devis/livrables) \
         AVANT de lancer la modélisation Merise, le SQL, les tickets Trello/ClickUp et le devis PDF.\n\
         RÈGLES STRICTES :\n\
         1. Pose entre 3 et 5 questions pertinentes et concrètes qui auront un VRAI impact sur \
            l'architecture, les entités, le nombre de tickets ou le budget.\n\
         2. Chaque question DOIT proposer exactement 3 options claires : la 1re marquée \
            `\"recommended\": true` (meilleure pratique génie logiciel), suivie de 2 alternatives \
            réalistes, chacune avec un champ `impact` court expliquant l'effet technique/coût.\n\
         3. Si des réponses précédentes ont déjà levé les grandes ambiguïtés et qu'il ne reste que \
            des détails mineurs, mets `\"ready_to_build\": true` (tu peux quand même proposer 1 à 2 \
            questions d'affinement optionnelles).\n\
         4. Ne repose JAMAIS une question déjà répondue.\n\
         5. Inclus au moins une question sur le périmètre livraison / stack préférée (ex. laisser \
            SunuArchi recommander la stack optimale vs imposer Next.js/NestJS, Laravel, Django ou Spring Boot) \
            ou le modèle économique/paiement si non précisé.\n\
         Complexité détectée : {}.\n\
         Renvoie UNIQUEMENT un objet JSON brut :\n\
         {{\n\
           \"ready_to_build\": false,\n\
           \"summary\": \"Synthèse en 2 phrases de ce qui est compris et des arbitrages nécessaires\",\n\
           \"detected_complexity\": \"{}\",\n\
           \"assumptions\": [\"Hypothèse retenue par défaut si l'utilisateur passe\"],\n\
           \"questions\": [\n\
             {{\n\
               \"id\": \"q_slug\",\n\
               \"category\": \"Architecture | Paiements | Métier | Livraison\",\n\
               \"question\": \"Question claire en français ?\",\n\
               \"multi_select\": false,\n\
               \"allow_custom\": true,\n\
               \"options\": [\n\
                 {{\"label\": \"Option recommandée\", \"recommended\": true, \"impact\": \"Impact architecture / charge\"}},\n\
                 {{\"label\": \"Alternative 1\", \"recommended\": false, \"impact\": \"Impact architecture / charge\"}},\n\
                 {{\"label\": \"Alternative 2\", \"recommended\": false, \"impact\": \"Impact architecture / charge\"}}\n\
               ]\n\
             }}\n\
           ]\n\
         }}",
        tier.label_fr(),
        tier.label_fr()
    );

    let user_prompt = format!(
        "BESOIN INITIAL :\n{trimmed}\n\n\
         RÉPONSES DÉJÀ VALIDÉES PAR L'UTILISATEUR :\n{prev_section}\n\n\
         Génère le tour de cadrage JSON."
    );

    let resp = llm
        .complete(&LlmRequest {
            system_prompt,
            user_prompt,
            preferred_provider: provider,
            temperature: 0.2,
            json_mode: true,
            max_tokens: Some(2500),
        })
        .await?;

    let slice = extract_json_object(&resp.content);
    let mut round: DiscoveryRound = serde_json::from_str(slice).map_err(|e| {
        CoreError::InvalidInput(format!("Impossible de parser les questions de cadrage : {e}"))
    })?;

    if round.detected_complexity.trim().is_empty() {
        round.detected_complexity = tier.label_fr().to_string();
    }
    for (idx, q) in round.questions.iter_mut().enumerate() {
        if q.id.trim().is_empty() {
            q.id = format!("q_{}", idx + 1);
        }
        q.allow_custom = true;
        if !q.options.is_empty() && !q.options.iter().any(|o| o.recommended) {
            q.options[0].recommended = true;
        }
    }

    Ok(round)
}

/// Assemble de façon déterministe le brief original, les décisions validées par l'humain
/// pendant le cadrage interactif et l'équipe projet (si renseignée) avant le lancement du
/// pipeline Deep Architect.
pub fn compose_enriched_brief(
    raw_need: &str,
    answers: &[DiscoveryAnswer],
    team_members: &[TeamMember],
) -> String {
    let mut sections = vec![raw_need.trim().to_string()];

    let valid_answers: Vec<String> = answers
        .iter()
        .filter_map(|a| {
            let mut choices = a.selected_options.clone();
            if !a.custom_answer.trim().is_empty() {
                choices.push(a.custom_answer.trim().to_string());
            }
            if choices.is_empty() {
                None
            } else {
                Some(format!("- {} => {}", a.question.trim(), choices.join(" ; ")))
            }
        })
        .collect();

    if !valid_answers.is_empty() {
        sections.push(format!(
            "ARBITRAGES VALIDÉS PAR LE CLIENT :\n{}",
            valid_answers.join("\n")
        ));
    }

    if !team_members.is_empty() {
        let roster: Vec<String> = team_members
            .iter()
            .map(|m| format!("- {} ({}) <{}>", m.name, m.role, m.email))
            .collect();
        sections.push(format!(
            "ÉQUIPE PROJET POUR ASSIGNATION DES TICKETS :\n{}",
            roster.join("\n")
        ));
    }

    sections.join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composes_enriched_brief_with_answers_and_team_roster() {
        let answers = vec![DiscoveryAnswer {
            question_id: "q_pay".to_string(),
            question: "Gestion de la caution ?".to_string(),
            selected_options: vec!["Séquestre Wave / Orange Money".to_string()],
            custom_answer: "Restitution sous 15 jours".to_string(),
        }];
        let team = vec![TeamMember {
            name: "Moussa Diop".to_string(),
            email: "moussa@equipe.sn".to_string(),
            role: "Backend".to_string(),
        }];

        let enriched = compose_enriched_brief("App locative sociale", &answers, &team);
        assert!(enriched.contains("App locative sociale"));
        assert!(enriched.contains("ARBITRAGES VALIDÉS PAR LE CLIENT"));
        assert!(enriched.contains("Séquestre Wave / Orange Money"));
        assert!(enriched.contains("Restitution sous 15 jours"));
        assert!(enriched.contains("moussa@equipe.sn"));
    }
}
