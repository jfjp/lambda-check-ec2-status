# 特定状態のEC2インスタンスを出力

## 入力

以下をSNSイベントとして受け取る

- アカウントID
  - 省略可能
- 処理実行時にassume-roleするrole arn
  - 指定されていなければassume-roleしない
- 対象となる状態(EC2 state, runningやstoppedなど)
  - default: running
- 対象外となるインスタンスタグNameとValue 
  - default: Environment=production
  - 大文字小文字は無視
- 送信先chatwork room id
```
{
    "account_id": "account id",
    "role_arn": "role arn",
    "state_names": "state names",
    "production_tag_key": "tag key to exclude",
    "production_tag_value": "tag value to exclude",
    "room_id": "chatwork room id",
}
```

## 出力

以下をpayloadとしてnotification service apiの/notifications/simple/chatwork/messagesにPOSTする

```
{
    "roomId": "chatwork room id",
    "message": "message body",
}
```