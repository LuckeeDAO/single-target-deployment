//! 单目标决策部署配置使用示例
//!
//! 展示如何在 Neutron 和其他链上使用合约

use cosmwasm_std::Uint128;
use small_scale_single_target_contract::{
    InstantiateMsg, ExecuteMsg, QueryMsg,
    LotterySession, LotteryResult, Commitment, LotteryStatus,
};

/// 示例：创建抽奖会话
pub fn create_lottery_example() -> ExecuteMsg {
    ExecuteMsg::CreateLotteryFromNft {
        title: "Neutron Lottery Example".to_string(),
        description: "An example lottery on Neutron network".to_string(),
        nft_contract: "neutron1nftcontract...".to_string(),
    }
}

/// 示例：提交承诺
pub fn submit_commitment_example(session_id: String) -> ExecuteMsg {
    ExecuteMsg::SubmitCommitment {
        session_id,
        commitment_hash: "0x1234567890abcdef...".to_string(),
        salt: "random_salt_12345".to_string(),
    }
}

/// 示例：揭示投票
pub fn reveal_vote_example(session_id: String) -> ExecuteMsg {
    ExecuteMsg::RevealVote {
        session_id,
        vote_data: cosmwasm_std::Binary::from_base64("YWxpY2Vfdm90ZV9kYXRh").unwrap(),
        salt: "random_salt_12345".to_string(),
    }
}

/// 示例：执行抽奖
pub fn execute_lottery_example(session_id: String) -> ExecuteMsg {
    ExecuteMsg::ExecuteLottery {
        session_id,
        random_seed: Some(12345), // 可选：指定随机种子
    }
}

/// 示例：查询抽奖会话
pub fn query_lottery_session(session_id: String) -> QueryMsg {
    QueryMsg::GetLotterySession { session_id }
}

/// 示例：查询抽奖结果
pub fn query_lottery_result(session_id: String) -> QueryMsg {
    QueryMsg::GetLotteryResult { session_id }
}

/// 示例：查询合约统计
pub fn query_contract_stats() -> QueryMsg {
    QueryMsg::GetContractStats {}
}

/// 示例：列出所有会话
pub fn query_list_sessions() -> QueryMsg {
    QueryMsg::ListSessions {
        start_after: None,
        limit: Some(10),
        status: None,
    }
}

/// 示例：列出活跃会话
pub fn query_active_sessions() -> QueryMsg {
    QueryMsg::ListSessions {
        start_after: None,
        limit: Some(10),
        status: Some(LotteryStatus::CommitmentPhase),
    }
}

/// 示例：Neutron 网络配置
pub fn neutron_instantiate_example() -> InstantiateMsg {
    InstantiateMsg {
        admin: "neutron1admin...".to_string(),
        min_participants: 2,
        max_participants: 1000,
        default_commitment_duration: 86400, // 24小时
        default_reveal_duration: 86400,     // 24小时
        fee_amount: Some(Uint128::new(1000)), // 1000 untrn 手续费
    }
}

/// 示例：Luckee DAO 网络配置
pub fn luckee_dao_instantiate_example() -> InstantiateMsg {
    InstantiateMsg {
        admin: "luckee1admin...".to_string(),
        min_participants: 2,
        max_participants: 1000,
        default_commitment_duration: 86400, // 24小时
        default_reveal_duration: 86400,     // 24小时
        fee_amount: None, // 无手续费
    }
}

/// 示例：处理抽奖结果
pub fn handle_lottery_result(result: &LotteryResult) {
    println!("抽奖结果:");
    println!("  会话ID: {}", result.session_id);
    println!("  获胜者: {}", result.winner);
    println!("  随机种子: {}", result.random_seed);
    println!("  随机数: {}", result.random_number);
    println!("  结果哈希: {}", result.result_hash);
    println!("  参与者总数: {}", result.total_participants);
    println!("  执行时间: {}", result.executed_at);
    println!("  算法类型: {}", result.algorithm_type);
}

/// 示例：处理抽奖会话
pub fn handle_lottery_session(session: &LotterySession) {
    println!("抽奖会话:");
    println!("  会话ID: {}", session.session_id);
    println!("  标题: {}", session.title);
    println!("  描述: {}", session.description);
    println!("  创建者: {}", session.creator);
    println!("  参与者数量: {}", session.participants.len());
    println!("  状态: {:?}", session.status);
    println!("  创建时间: {}", session.created_at);
    println!("  承诺截止: {}", session.commitment_deadline);
    println!("  揭示截止: {}", session.reveal_deadline);
    
    // 等权重版本无需打印权重
    
    if let Some(result) = &session.result {
        println!("  结果: 已生成");
        handle_lottery_result(result);
    } else {
        println!("  结果: 未生成");
    }
}

/// 示例：处理承诺
pub fn handle_commitment(commitment: &Commitment) {
    println!("承诺信息:");
    println!("  会话ID: {}", commitment.session_id);
    println!("  参与者: {}", commitment.participant);
    println!("  承诺哈希: {}", commitment.commitment_hash);
    println!("  盐值: {}", commitment.salt);
    println!("  提交时间: {}", commitment.submitted_at);
}

/// 示例：完整的抽奖流程
pub fn complete_lottery_flow_example() {
    println!("=== 完整抽奖流程示例 ===");
    
    // 1. 创建抽奖会话
    println!("1. 创建抽奖会话");
    let create_msg = create_lottery_example();
    println!("  消息: {:?}", create_msg);
    
    // 2. 提交承诺
    println!("2. 提交承诺");
    let session_id = "lottery_000001".to_string();
    let commit_msg = submit_commitment_example(session_id.clone());
    println!("  消息: {:?}", commit_msg);
    
    // 3. 揭示投票
    println!("3. 揭示投票");
    let reveal_msg = reveal_vote_example(session_id.clone());
    println!("  消息: {:?}", reveal_msg);
    
    // 4. 执行抽奖
    println!("4. 执行抽奖");
    let execute_msg = execute_lottery_example(session_id.clone());
    println!("  消息: {:?}", execute_msg);
    
    // 5. 查询结果
    println!("5. 查询结果");
    let query_msg = query_lottery_result(session_id);
    println!("  消息: {:?}", query_msg);
    
    println!("=== 流程完成 ===");
}

/// 示例：多链部署配置
pub fn multi_chain_deployment_example() {
    println!("=== 多链部署配置示例 ===");
    
    // Neutron 配置
    println!("Neutron 配置:");
    let neutron_config = neutron_instantiate_example();
    println!("  {:?}", neutron_config);
    
    // Luckee DAO 配置
    println!("Luckee DAO 配置:");
    let luckee_config = luckee_dao_instantiate_example();
    println!("  {:?}", luckee_config);
    
    println!("=== 配置完成 ===");
}

fn main() {
    // 运行示例
    complete_lottery_flow_example();
    multi_chain_deployment_example();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_lottery_example() {
        let msg = create_lottery_example();
        assert_eq!(msg, ExecuteMsg::CreateLotteryFromNft {
            title: "Neutron Lottery Example".to_string(),
            description: "An example lottery on Neutron network".to_string(),
            nft_contract: "neutron1nftcontract...".to_string(),
        });
    }

    #[test]
    fn test_neutron_instantiate_example() {
        let msg = neutron_instantiate_example();
        assert_eq!(msg.admin, "neutron1admin...");
        assert_eq!(msg.min_participants, 2);
        assert_eq!(msg.max_participants, 1000);
        assert_eq!(msg.fee_amount, Some(Uint128::new(1000)));
    }

    #[test]
    fn test_luckee_dao_instantiate_example() {
        let msg = luckee_dao_instantiate_example();
        assert_eq!(msg.admin, "luckee1admin...");
        assert_eq!(msg.min_participants, 2);
        assert_eq!(msg.max_participants, 1000);
        assert_eq!(msg.fee_amount, None);
    }
}